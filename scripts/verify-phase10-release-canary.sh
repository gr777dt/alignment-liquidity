#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
mkdir -p .codex-logs
test -z "${PYTHONOPTIMIZE:-}"
test -z "${RUSTUP_TOOLCHAIN:-}"
test -z "${PHASE10_CANARY_RESULT:-}"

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

expected_git_identity="gr777dt <302641503+gr777dt@users.noreply.github.com>"
canary_commit="$(git rev-parse HEAD)"
canary_tree="$(git rev-parse HEAD^{tree})"
assert_canary_git_state() {
  test "$(git rev-parse HEAD)" = "$canary_commit"
  test "$(git rev-parse HEAD^{tree})" = "$canary_tree"
  test "$(git show -s --format='%an <%ae>' "$canary_commit")" = \
    "$expected_git_identity"
  test "$(git show -s --format='%cn <%ce>' "$canary_commit")" = \
    "$expected_git_identity"
}
assert_canary_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"

deployed_fixture="tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so"
test "$(wc -c < "$deployed_fixture" | tr -d '[:space:]')" -eq 2174352
test "$(shasum -a 256 "$deployed_fixture" | cut -d ' ' -f 1)" = \
  "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7
test "$(
  rg -c '^fn test_3_add_and_permanently_lock\(\) \{$' \
    tests/src/meteora_integration.rs
)" -eq 1

if test "${PHASE10_CANARY_SKIP_BUILD:-0}" != 1; then
  CARGO_NET_OFFLINE=true "$anchor_cli" build --ignore-keys
fi
cmp target/idl/alignment_liquidity.json idls/alignment_liquidity.json
bash scripts/verify-phase10-release.sh

phase10_rpc_port=33600
phase10_websocket_port=33601
phase10_faucet_port=33602
phase10_gossip_port=33603
phase10_dynamic_ports=33604-33700

check_ports_available() {
  python3 - "$1" "$2" "$3" "$4" "$5" <<'PY'
import socket
import sys

ports = [int(value) for value in sys.argv[1:5]]
dynamic_start, dynamic_end = (int(value) for value in sys.argv[5].split("-", 1))
ports.extend(range(dynamic_start, dynamic_end + 1))
for port in ports:
    for socket_type in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
        probe = socket.socket(socket.AF_INET, socket_type)
        try:
            probe.bind(("127.0.0.1", port))
        finally:
            probe.close()
PY
}

wait_for_ports_available() {
  local attempts=240

  for _ in $(seq 1 "$attempts"); do
    if check_ports_available "$1" "$2" "$3" "$4" "$5" \
      >/dev/null 2>&1; then
      printf 'PHASE10_CANARY_PORTS_RELEASED_OK\n'
      return
    fi
    sleep 0.25
  done
  check_ports_available "$1" "$2" "$3" "$4" "$5"
  printf 'PHASE10_CANARY_PORTS_RELEASED_OK\n'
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
}

phase10_runtime_dir="$(
  mktemp -d "$repository_root/.codex-logs/v3-phase10-canary.XXXXXX"
)"
phase10_validator_log="$phase10_runtime_dir/validator.log"
phase10_test_log="$phase10_runtime_dir/canary.log"
phase10_test_status="$phase10_runtime_dir/canary.status"
phase10_result_json="$phase10_runtime_dir/canary-result.json"
phase10_rpc_url="http://127.0.0.1:${phase10_rpc_port}"
phase10_validator_pid=""

if test -n "${PHASE10_CANARY_KEYPAIR:-}"; then
  phase10_wallet="$PHASE10_CANARY_KEYPAIR"
  case "$phase10_wallet" in
    /*) ;;
    *) phase10_wallet="$repository_root/$phase10_wallet" ;;
  esac
  test -f "$phase10_wallet"
  test ! -L "$phase10_wallet"
  case "$phase10_wallet" in
    "$repository_root"/*)
      phase10_wallet_relative="${phase10_wallet#"$repository_root"/}"
      ! git ls-files --error-unmatch "$phase10_wallet_relative" \
        >/dev/null 2>&1
      git check-ignore --quiet -- "$phase10_wallet_relative"
      ;;
  esac
  phase10_key_source="provided-local"
else
  phase10_wallet="$phase10_runtime_dir/canary-authority.json"
  umask 077
  "$solana_keygen" new --no-bip39-passphrase --silent --force \
    --outfile "$phase10_wallet"
  chmod 600 "$phase10_wallet"
  phase10_key_source="generated-local"
fi
case "$(uname -s)" in
  Darwin)
    phase10_wallet_mode="$(stat -f '%Lp' "$phase10_wallet")"
    ;;
  Linux)
    phase10_wallet_mode="$(stat -c '%a' "$phase10_wallet")"
    ;;
  *)
    printf 'PHASE10_CANARY_UNSUPPORTED_PLATFORM\n' >&2
    exit 1
    ;;
esac
test "$phase10_wallet_mode" = "600"
phase10_authority="$("$solana_keygen" pubkey "$phase10_wallet")"
if test -n "${PHASE10_EXPECTED_CANARY_AUTHORITY:-}"; then
  test "$phase10_authority" = "$PHASE10_EXPECTED_CANARY_AUTHORITY"
fi

cleanup_phase10_validator() {
  if test -n "$phase10_validator_pid"; then
    kill "$phase10_validator_pid" 2>/dev/null || true
    wait "$phase10_validator_pid" 2>/dev/null || true
    phase10_validator_pid=""
  fi
}

phase10_exit_handler() {
  local exit_code=$?
  local port_release_status

  trap - EXIT
  set +e
  cleanup_phase10_validator
  wait_for_ports_available \
    "$phase10_rpc_port" \
    "$phase10_websocket_port" \
    "$phase10_faucet_port" \
    "$phase10_gossip_port" \
    "$phase10_dynamic_ports"
  port_release_status=$?
  if test "$port_release_status" -ne 0; then
    printf 'PHASE10_CANARY_PORT_RELEASE_FAILED exit=%s\n' \
      "$port_release_status"
    if test "$exit_code" -eq 0; then
      exit_code="$port_release_status"
    fi
  fi
  if test "$exit_code" -ne 0; then
    printf 'PHASE10_CANARY_FAILED exit=%s runtime=%s\n' \
      "$exit_code" \
      "$phase10_runtime_dir"
  fi
  exit "$exit_code"
}
trap phase10_exit_handler EXIT

check_ports_available \
  "$phase10_rpc_port" \
  "$phase10_websocket_port" \
  "$phase10_faucet_port" \
  "$phase10_gossip_port" \
  "$phase10_dynamic_ports"
printf 'PHASE10_CANARY_RUNTIME_DIR %s\n' "$phase10_runtime_dir"
printf 'PHASE10_CANARY_AUTHORITY pubkey=%s source=%s production_authority=deployment-time-input\n' \
  "$phase10_authority" \
  "$phase10_key_source"

"$solana_test_validator" \
  --reset \
  --ledger "$phase10_runtime_dir/ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$phase10_rpc_port" \
  --faucet-port "$phase10_faucet_port" \
  --gossip-port "$phase10_gossip_port" \
  --dynamic-port-range "$phase10_dynamic_ports" \
  --limit-ledger-size 50000 \
  --upgradeable-program \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    target/deploy/alignment_liquidity.so \
    "$phase10_wallet" \
  --upgradeable-program \
    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG \
    "$deployed_fixture" \
    "$phase10_wallet" \
  >"$phase10_validator_log" 2>&1 &
phase10_validator_pid=$!

wait_for_validator \
  "$phase10_validator_pid" \
  "$phase10_rpc_url" \
  "$phase10_validator_log"

set +e
ALIGNMENT_PHASE10_CANARY=1 \
ALIGNMENT_PHASE10_CANARY_AUTHORITY="$phase10_authority" \
ALIGNMENT_PHASE7_METRICS=0 \
METEORA_FIXTURE_PROFILE=deployed \
LOCAL_VALIDATOR_RPC_URL="$phase10_rpc_url" \
ANCHOR_WALLET="$phase10_wallet" \
  cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib \
    meteora_integration::test_3_add_and_permanently_lock \
    -- --exact --nocapture --test-threads=1 \
    >"$phase10_test_log" 2>&1
phase10_test_result=$?
set -e
printf '%s\n' "$phase10_test_result" >"$phase10_test_status"
test "$phase10_test_result" -eq 0
test "$(
  rg -c \
    '^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out; finished in [0-9.]+s$' \
    "$phase10_test_log" || true
)" -eq 1

python3 - \
  "$phase10_test_log" \
  "$phase10_authority" \
  "$phase10_result_json" \
  "$canary_commit" \
  "$canary_tree" <<'PY'
import json
import pathlib
import shlex
import sys

log_path = pathlib.Path(sys.argv[1])
expected_authority = sys.argv[2]
result_path = pathlib.Path(sys.argv[3])
candidate_commit = sys.argv[4]
candidate_tree = sys.argv[5]
marker = "PHASE10_LOCAL_CANARY_OK "
lines = [
    line[line.index(marker) :]
    for line in log_path.read_text().splitlines()
    if marker in line
]
assert len(lines) == 1
fields = {}
for part in shlex.split(lines[0][len(marker) :]):
    key, value = part.split("=", 1)
    assert key not in fields
    fields[key] = value

assert set(fields) == {
    "authority",
    "reserve_lamports",
    "prefunding_target_lamports",
    "rent_ceiling_lamports",
    "measured_rent_debit_lamports",
    "authority_after_lamports",
    "initialization_base_debit",
    "initialization_wsol_debit",
    "initialization_signature",
    "initialization_slot",
    "add_base_debit",
    "add_wsol_debit",
    "add_signature",
    "add_slot",
    "config",
    "protocol_authority",
    "base_mint",
    "launch",
    "pool",
    "position",
    "position_nft_mint",
    "position_nft_account",
    "base_source",
    "wsol_source",
    "base_vault",
    "wsol_vault",
    "final_locked_liquidity",
}
expected_exact = {
    "authority": expected_authority,
    "reserve_lamports": "500000000",
    "prefunding_target_lamports": "3000000000",
    "rent_ceiling_lamports": "30000000",
    "initialization_base_debit": "1000000",
    "initialization_wsol_debit": "1000000",
    "add_base_debit": "10000",
    "add_wsol_debit": "10000",
    "config": "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a",
    "protocol_authority": "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN",
    "wsol_source": "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK",
    "final_locked_liquidity": str(1_009_900 << 64),
}
for key, value in expected_exact.items():
    assert fields[key] == value
for key in (
    "initialization_signature",
    "initialization_slot",
    "add_signature",
    "add_slot",
    "base_mint",
    "launch",
    "pool",
    "position",
    "position_nft_mint",
    "position_nft_account",
    "base_source",
    "base_vault",
    "wsol_vault",
):
    assert fields[key]
assert int(fields["initialization_slot"]) > 0
assert int(fields["add_slot"]) >= int(fields["initialization_slot"])

measured = int(fields["measured_rent_debit_lamports"])
authority_after = int(fields["authority_after_lamports"])
assert 0 < measured <= 30_000_000
assert authority_after == 3_000_000_000 - measured
assert authority_after >= 500_000_000
assert 3_000_000_000 >= 30_000_000 + 500_000_000
numeric_keys = {
    "reserve_lamports",
    "prefunding_target_lamports",
    "rent_ceiling_lamports",
    "measured_rent_debit_lamports",
    "authority_after_lamports",
    "initialization_base_debit",
    "initialization_wsol_debit",
    "initialization_slot",
    "add_base_debit",
    "add_wsol_debit",
    "add_slot",
}
result = {
    "schema": "alignment-liquidity-phase10-local-canary-v1",
    "candidate_commit": candidate_commit,
    "candidate_tree": candidate_tree,
    "network": "local Agave only",
    "public_cluster_config_initialized": False,
    "fixture_profile": "deployed",
    "private_key_material_present": False,
    "wrapper_program": "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv",
    "meteora_program": "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG",
    "fixture_capture_slot": 435283743,
    "fixture_sha256": (
        "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
    ),
}
for key, value in fields.items():
    result[key] = int(value) if key in numeric_keys else value
result_path.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
print(lines[0])
print(
    "PHASE10_CANARY_VALUES_OK "
    f"measured_rent_debit_lamports={measured} "
    f"authority_after_lamports={authority_after}"
)
PY

PHASE10_CANARY_RESULT="$phase10_result_json" \
  bash scripts/verify-phase10-release.sh

assert_canary_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"
cleanup_phase10_validator
wait_for_ports_available \
  "$phase10_rpc_port" \
  "$phase10_websocket_port" \
  "$phase10_faucet_port" \
  "$phase10_gossip_port" \
  "$phase10_dynamic_ports"

printf 'PHASE10_CANARY_COMMIT %s\n' "$canary_commit"
printf 'PHASE10_CANARY_TREE %s\n' "$canary_tree"
printf 'PHASE10_CANARY_WRAPPER_PROGRAM %s\n' \
  "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv"
printf 'PHASE10_CANARY_METEORA_PROGRAM %s\n' \
  "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG"
printf 'PHASE10_CANARY_DEPLOYED_CAPTURE_SLOT %s\n' "435283743"
printf 'PHASE10_CANARY_DEPLOYED_FIXTURE_SHA256 %s\n' \
  "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
printf 'PHASE10_CANARY_RESULT_JSON %s\n' "$phase10_result_json"
shasum -a 256 \
  "$phase10_validator_log" \
  "$phase10_test_log" \
  "$phase10_test_status" \
  "$phase10_result_json" \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
trap - EXIT
printf 'PHASE10_RELEASE_CANARY_OK\n'
