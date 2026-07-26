#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
test -z "${ALIGNMENT_PHASE10_CANARY:-}"
test -z "${ALIGNMENT_PHASE10_CANARY_AUTHORITY:-}"
mkdir -p .codex-logs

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
test -z "${RUSTUP_TOOLCHAIN:-}"

AGAVE_BIN_DIR="$agave_bin_dir" \
ANCHOR_BIN="$anchor_cli" \
  bash scripts/verify-phase3-bootstrap-wsol.sh

test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7
test "$(
  rg -c '^fn test_1_initialize_and_permanently_lock\(\) \{$' \
    tests/src/meteora_integration.rs
)" -eq 1
test "$(
  rg -c '^fn test_3_add_and_permanently_lock\(\) \{$' \
    tests/src/meteora_integration.rs
)" -eq 1
test "$(
  rg -c \
    '^    fn initial_wsol_surplus_boundaries_equal_prefund_above_runtime_reserve\(\) \{$' \
    programs/alignment-liquidity/src/features/meteora/fee.rs
)" -eq 1
test "$(
  rg -c \
    '^    fn initial_vault_accounting_uses_checked_expected_wsol_surplus\(\) \{$' \
    programs/alignment-liquidity/src/features/meteora/fee.rs
)" -eq 1

CARGO_NET_OFFLINE=true "$anchor_cli" build --ignore-keys
cmp target/idl/alignment_liquidity.json idls/alignment_liquidity.json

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
print("PHASE4_PORT_PREFLIGHT_OK")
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

phase4_validator_pid=""
cleanup_phase4_validator() {
  if test -n "$phase4_validator_pid"; then
    kill "$phase4_validator_pid" 2>/dev/null || true
    wait "$phase4_validator_pid" 2>/dev/null || true
    phase4_validator_pid=""
  fi
}
trap cleanup_phase4_validator EXIT

phase4_runtime_dir="$(mktemp -d .codex-logs/v3-phase4-runtime.XXXXXX)"
phase4_wallet="$phase4_runtime_dir/wallet.json"
phase4_validator_log="$phase4_runtime_dir/validator.log"
phase4_broad1_log="$phase4_runtime_dir/broad-test-1.log"
phase4_rpc_port=18899
phase4_faucet_port=18900
phase4_gossip_port=29001
phase4_dynamic_ports=29002-29100
phase4_rpc_url="http://127.0.0.1:${phase4_rpc_port}"

preflight_ports \
  "$phase4_rpc_port" \
  "$phase4_faucet_port" \
  "$phase4_gossip_port" \
  "$phase4_dynamic_ports"
"$solana_keygen" new --no-bip39-passphrase --silent --force \
  --outfile "$phase4_wallet"
"$solana_test_validator" \
  --reset \
  --ledger "$phase4_runtime_dir/ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$phase4_rpc_port" \
  --faucet-port "$phase4_faucet_port" \
  --gossip-port "$phase4_gossip_port" \
  --dynamic-port-range "$phase4_dynamic_ports" \
  --limit-ledger-size 50000 \
  --upgradeable-program \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    target/deploy/alignment_liquidity.so \
    "$phase4_wallet" \
  --upgradeable-program \
    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG \
    tests/fixtures/cp_amm.so \
    "$phase4_wallet" \
  >"$phase4_validator_log" 2>&1 &
phase4_validator_pid=$!

wait_for_validator \
  "$phase4_validator_pid" \
  "$phase4_rpc_url" \
  "$phase4_validator_log"
ANCHOR_WALLET="$repository_root/$phase4_wallet" \
  cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib \
    meteora_integration::test_1_initialize_and_permanently_lock \
    -- --exact --nocapture --test-threads=1 2>&1 | tee "$phase4_broad1_log"
test "$(
  rg -c 'PHASE4_OPTION1_PREFUND_BOUNDARY_OK ' "$phase4_broad1_log"
)" -eq 5
for phase4_boundary_label in \
  zero \
  below_r \
  equal_r \
  r_plus_one \
  above_r_larger
do
  test "$(
    rg -c \
      "PHASE4_OPTION1_PREFUND_BOUNDARY_OK label=${phase4_boundary_label} " \
      "$phase4_broad1_log"
  )" -eq 1
done
ANCHOR_WALLET="$repository_root/$phase4_wallet" \
  cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib \
    meteora_integration::test_3_add_and_permanently_lock \
    -- --exact --nocapture --test-threads=1

cleanup_phase4_validator
trap - EXIT

printf 'PHASE4_VALIDATOR_LOG %s\n' "$phase4_validator_log"
shasum -a 256 \
  "$phase4_validator_log" \
  "$phase4_broad1_log" \
  tests/src/meteora_integration.rs \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
git diff --check
printf 'PHASE4_LIVENESS_IMPLEMENTED_GATES_OK\n'
