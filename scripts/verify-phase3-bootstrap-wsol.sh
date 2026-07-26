#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
mkdir -p .codex-logs
test -z "${PYTHONOPTIMIZE:-}"

agave_bin_dir="${AGAVE_BIN_DIR:-}"
if test -z "$agave_bin_dir"; then
  agave_bin_dir="$(dirname "$(command -v solana-test-validator)")"
fi
solana_test_validator="$agave_bin_dir/solana-test-validator"
solana_keygen="$agave_bin_dir/solana-keygen"
solana_cli="$agave_bin_dir/solana"

anchor_cli="${ANCHOR_BIN:-}"
if test -z "$anchor_cli"; then
  anchor_cli="$(command -v anchor)"
fi

test "$("$solana_test_validator" --version)" = \
  "solana-test-validator 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$("$solana_keygen" --version)" = \
  "solana-keygen 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$("$solana_cli" --version)" = \
  "solana-cli 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$("$anchor_cli" --version)" = "anchor-cli 1.0.2"

if test "${FINAL_VERIFIER_SKIP_PHASE2:-0}" != 1; then
  AGAVE_BIN_DIR="$agave_bin_dir" bash scripts/verify-phase2-evidence.sh
fi

cargo +1.93.0 fmt --all -- --check
cargo +1.93.0 test --locked -p alignment-liquidity --lib
cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib support::
cargo +1.93.0 check --locked -p alignment-liquidity-tests --all-targets
cargo +1.93.0 clippy --locked --workspace --all-targets -- -D warnings

CARGO_NET_OFFLINE=true "$anchor_cli" build --ignore-keys
cmp target/idl/alignment_liquidity.json idls/alignment_liquidity.json

jq -e '
  .address == "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv"
  and (.instructions | map(.name) | sort) == [
    "add_and_lock_meteora_liquidity",
    "initialize_config",
    "initialize_launch",
    "initialize_meteora_compounding_pool"
  ]
  and (
    .instructions[]
    | select(.name == "initialize_config")
    | (.accounts | map(.name)) == [
        "config",
        "protocol_authority",
        "bootstrap_authority",
        "wrapper_program",
        "wrapper_program_data",
        "system_program"
      ]
      and (.accounts[0].writable == true)
      and (.accounts[2].writable == true)
      and (.accounts[2].signer == true)
      and (
        .accounts[3].address
        == "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv"
      )
      and (.args | map(.name)) == [
        "min_authority_reserve_lamports",
        "operational_authority"
      ]
      and .args[0].type == "u64"
      and .args[1].type == "pubkey"
  )
  and (
    .instructions[]
    | select(.name == "initialize_launch")
    | (.accounts | map(.name)) == [
        "config",
        "operational_authority",
        "base_mint",
        "quote_mint",
        "base_token_program",
        "quote_token_program",
        "base_badge",
        "launch",
        "system_program"
      ]
      and (
        .accounts[]
        | select(.name == "quote_mint")
        | .address == "So11111111111111111111111111111111111111112"
      )
      and (
        .accounts[]
        | select(.name == "quote_token_program")
        | .address == "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
      )
  )
  and (
    [
      .instructions[]
      | select(
          .name == "initialize_meteora_compounding_pool"
          or .name == "add_and_lock_meteora_liquidity"
        )
      | (
          (
            .accounts[]
            | select(.name == "quote_mint")
            | .address
          )
          == "So11111111111111111111111111111111111111112"
          and (
            (
              .accounts[]
              | select(.name == "quote_token_program")
              | .address
            )
            == "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
          )
        )
    ]
    == [true, true]
  )
  and (
    .types[]
    | select(.name == "ProtocolConfig")
    | (.type.fields | map(.name)) == [
        "version",
        "operational_authority",
        "min_authority_reserve_lamports",
        "config_bump",
        "protocol_authority_bump"
      ]
  )
  and (
    .types[]
    | select(.name == "Launch")
    | (.type.fields | map(.name)) == [
        "version",
        "status",
        "config",
        "base_mint",
        "quote_mint",
        "base_token_program",
        "quote_token_program",
        "base_decimals",
        "quote_decimals",
        "base_mint_profile",
        "quote_mint_profile",
        "meteora_pool",
        "meteora_position",
        "position_nft_mint",
        "position_nft_account",
        "cumulative_base_deposited",
        "cumulative_quote_deposited",
        "cumulative_liquidity_locked",
        "config_bump",
        "launch_bump",
        "protocol_authority_bump",
        "position_nft_mint_bump"
      ]
  )
  and (
    [.errors[] | select(.code >= 6063) | .name]
    == [
      "InvalidWrapperProgram",
      "InvalidWrapperProgramOwner",
      "InvalidWrapperProgramState",
      "InvalidWrapperProgramData",
      "InvalidProgramDataOwner",
      "InvalidProgramDataState",
      "ImmutableWrapperProgram",
      "InvalidBootstrapAuthority",
      "InvalidOperationalAuthority",
      "InvalidWsolMint",
      "InvalidWsolTokenProgram",
      "InvalidWsolDecimals",
      "BaseMintIsWsol",
      "InvalidTokenOrientation",
      "InvalidWsolSourceAccount",
      "InvalidWsolVault",
      "InvalidWsolBadgeSentinel",
      "InvalidWsolNativeAccountState",
      "VaultDeficit",
      "VaultSurplusChanged"
    ]
  )
' idls/alignment_liquidity.json >/dev/null

test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7
test "$(rg -c 'has_one = operational_authority' \
  programs/alignment-liquidity/src/features/meteora/accounts.rs)" -eq 2
test "$(rg -c 'constraint = config.operational_authority == operational_authority.key\(\)' \
  programs/alignment-liquidity/src/features/launch/mod.rs)" -eq 1

preflight_ports() {
  python3 - "$1" "$2" "$3" "$4" <<'PY'
import socket
import sys

ports = [int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])]
dynamic_start, dynamic_end = (int(value) for value in sys.argv[4].split("-", 1))
ports.extend(range(dynamic_start, dynamic_end + 1))
for port in ports:
    for socket_type in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
        probe = socket.socket(socket.AF_INET, socket_type)
        try:
            probe.bind(("127.0.0.1", port))
        finally:
            probe.close()
print("PHASE3_PORT_PREFLIGHT_OK")
PY
}

wait_for_validator() {
  local validator_pid="$1"
  local rpc_url="$2"
  local validator_log="$3"
  local ready=0
  for _ in $(seq 1 120); do
    if ! kill -0 "$validator_pid" 2>/dev/null; then
      sed -n '1,200p' "$validator_log" >&2
      return 1
    fi
    if "$solana_cli" cluster-version --url "$rpc_url" >/dev/null 2>&1; then
      ready=1
      break
    fi
    sleep 0.25
  done
  test "$ready" -eq 1
  kill -0 "$validator_pid"
  "$solana_cli" cluster-version --url "$rpc_url"
}

phase3_runtime_pid=""
phase3_immutable_pid=""
cleanup_phase3_runtime() {
  if test -n "$phase3_runtime_pid"; then
    kill "$phase3_runtime_pid" 2>/dev/null || true
    wait "$phase3_runtime_pid" 2>/dev/null || true
    phase3_runtime_pid=""
  fi
}
cleanup_phase3_immutable() {
  if test -n "$phase3_immutable_pid"; then
    kill "$phase3_immutable_pid" 2>/dev/null || true
    wait "$phase3_immutable_pid" 2>/dev/null || true
    phase3_immutable_pid=""
  fi
}
trap 'cleanup_phase3_runtime; cleanup_phase3_immutable' EXIT

phase3_runtime_dir="$(mktemp -d .codex-logs/v3-phase3-runtime.XXXXXX)"
phase3_runtime_wallet="$phase3_runtime_dir/wallet.json"
phase3_runtime_validator_log="$phase3_runtime_dir/validator.log"
phase3_runtime_rpc_port="${PHASE3_RUNTIME_RPC_PORT:-32200}"
phase3_runtime_faucet_port="${PHASE3_RUNTIME_FAUCET_PORT:-32201}"
phase3_runtime_gossip_port="${PHASE3_RUNTIME_GOSSIP_PORT:-32202}"
phase3_runtime_dynamic_ports="${PHASE3_RUNTIME_DYNAMIC_PORTS:-32203-32300}"
phase3_runtime_rpc_url="http://127.0.0.1:${phase3_runtime_rpc_port}"

preflight_ports \
  "$phase3_runtime_rpc_port" \
  "$phase3_runtime_faucet_port" \
  "$phase3_runtime_gossip_port" \
  "$phase3_runtime_dynamic_ports"
"$solana_keygen" new --no-bip39-passphrase --silent --force \
  --outfile "$phase3_runtime_wallet"
"$solana_test_validator" \
  --reset \
  --ledger "$phase3_runtime_dir/ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$phase3_runtime_rpc_port" \
  --faucet-port "$phase3_runtime_faucet_port" \
  --gossip-port "$phase3_runtime_gossip_port" \
  --dynamic-port-range "$phase3_runtime_dynamic_ports" \
  --limit-ledger-size 50000 \
  --upgradeable-program \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    target/deploy/alignment_liquidity.so \
    "$phase3_runtime_wallet" \
  --upgradeable-program \
    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG \
    tests/fixtures/cp_amm.so \
    "$phase3_runtime_wallet" \
  >"$phase3_runtime_validator_log" 2>&1 &
phase3_runtime_pid=$!
wait_for_validator \
  "$phase3_runtime_pid" \
  "$phase3_runtime_rpc_url" \
  "$phase3_runtime_validator_log"
ANCHOR_WALLET="$phase3_runtime_wallet" \
LOCAL_VALIDATOR_RPC_URL="$phase3_runtime_rpc_url" \
  cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
    --bin verify_phase3_bootstrap_wsol
cleanup_phase3_runtime
printf 'PHASE3_RUNTIME_VALIDATOR_LOG %s\n' "$phase3_runtime_validator_log"
shasum -a 256 "$phase3_runtime_validator_log"

phase3_immutable_dir="$(mktemp -d .codex-logs/v3-phase3-immutable.XXXXXX)"
phase3_immutable_wallet="$phase3_immutable_dir/wallet.json"
phase3_immutable_validator_log="$phase3_immutable_dir/validator.log"
phase3_immutable_rpc_port="${PHASE3_IMMUTABLE_RPC_PORT:-32400}"
phase3_immutable_faucet_port="${PHASE3_IMMUTABLE_FAUCET_PORT:-32401}"
phase3_immutable_gossip_port="${PHASE3_IMMUTABLE_GOSSIP_PORT:-32402}"
phase3_immutable_dynamic_ports="${PHASE3_IMMUTABLE_DYNAMIC_PORTS:-32403-32500}"
phase3_immutable_rpc_url="http://127.0.0.1:${phase3_immutable_rpc_port}"

preflight_ports \
  "$phase3_immutable_rpc_port" \
  "$phase3_immutable_faucet_port" \
  "$phase3_immutable_gossip_port" \
  "$phase3_immutable_dynamic_ports"
"$solana_keygen" new --no-bip39-passphrase --silent --force \
  --outfile "$phase3_immutable_wallet"
"$solana_test_validator" \
  --reset \
  --ledger "$phase3_immutable_dir/ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$phase3_immutable_rpc_port" \
  --faucet-port "$phase3_immutable_faucet_port" \
  --gossip-port "$phase3_immutable_gossip_port" \
  --dynamic-port-range "$phase3_immutable_dynamic_ports" \
  --limit-ledger-size 50000 \
  --upgradeable-program \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    target/deploy/alignment_liquidity.so \
    "$phase3_immutable_wallet" \
  >"$phase3_immutable_validator_log" 2>&1 &
phase3_immutable_pid=$!
wait_for_validator \
  "$phase3_immutable_pid" \
  "$phase3_immutable_rpc_url" \
  "$phase3_immutable_validator_log"
"$solana_cli" airdrop 2 \
  "$("$solana_keygen" pubkey "$phase3_immutable_wallet")" \
  --url "$phase3_immutable_rpc_url"
"$solana_cli" program set-upgrade-authority \
  EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
  --final \
  --upgrade-authority "$phase3_immutable_wallet" \
  --keypair "$phase3_immutable_wallet" \
  --url "$phase3_immutable_rpc_url"
test "$(
  "$solana_cli" program show \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    --keypair "$phase3_immutable_wallet" \
    --url "$phase3_immutable_rpc_url" \
    --output json \
    | jq -r .authority
)" = "none"
ANCHOR_WALLET="$phase3_immutable_wallet" \
LOCAL_VALIDATOR_RPC_URL="$phase3_immutable_rpc_url" \
PHASE3_EXPECT_IMMUTABLE=1 \
  cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
    --bin verify_phase3_bootstrap_wsol
cleanup_phase3_immutable
printf 'PHASE3_IMMUTABLE_VALIDATOR_LOG %s\n' "$phase3_immutable_validator_log"
shasum -a 256 "$phase3_immutable_validator_log"
trap - EXIT

shasum -a 256 \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
git diff --check
printf 'PHASE2_METEORA_WSOL_EVIDENCE_OK\n'
printf 'PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK\n'
