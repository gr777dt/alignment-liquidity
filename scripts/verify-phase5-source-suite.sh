#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
mkdir -p .codex-logs
test -z "${PYTHONOPTIMIZE:-}"
test -z "${ALIGNMENT_PHASE10_CANARY:-}"
test -z "${ALIGNMENT_PHASE10_CANARY_AUTHORITY:-}"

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

meteora_fixture_profile="${METEORA_FIXTURE_PROFILE:-source}"
case "$meteora_fixture_profile" in
  source)
    suite_marker="PHASE5_SOURCE"
    suite_runtime_prefix="v3-phase5-source"
    meteora_fixture="tests/fixtures/cp_amm.so"
    meteora_fixture_size=1523720
    meteora_fixture_sha256="b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63"
    phase5_rpc_port=32600
    phase5_websocket_port=32601
    phase5_faucet_port=32602
    phase5_gossip_port=32603
    phase5_dynamic_ports=32604-32700
    ;;
  deployed)
    suite_marker="PHASE6_DEPLOYED"
    suite_runtime_prefix="v3-phase6-deployed"
    meteora_fixture="tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so"
    meteora_fixture_size=2174352
    meteora_fixture_sha256="16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
    phase5_rpc_port=33000
    phase5_websocket_port=33001
    phase5_faucet_port=33002
    phase5_gossip_port=33003
    phase5_dynamic_ports=33004-33100
    ;;
  *)
    printf 'unsupported METEORA_FIXTURE_PROFILE: %s\n' \
      "$meteora_fixture_profile" >&2
    exit 2
    ;;
esac

git ls-files --error-unmatch scripts/verify-phase5-source-suite.sh >/dev/null
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"

expected_git_identity="gr777dt <302641503+gr777dt@users.noreply.github.com>"
suite_commit="$(git rev-parse HEAD)"
suite_tree="$(git rev-parse HEAD^{tree})"
assert_suite_git_state() {
  test "$(git rev-parse HEAD)" = "$suite_commit"
  test "$(git rev-parse HEAD^{tree})" = "$suite_tree"
  test "$(git show -s --format='%an <%ae>' "$suite_commit")" = \
    "$expected_git_identity"
  test "$(git show -s --format='%cn <%ce>' "$suite_commit")" = \
    "$expected_git_identity"
}
assert_suite_git_state

if test "${FINAL_VERIFIER_SKIP_PHASE4:-0}" != 1; then
  ALIGNMENT_PHASE7_METRICS=0 \
  AGAVE_BIN_DIR="$agave_bin_dir" \
  ANCHOR_BIN="$anchor_cli" \
    bash scripts/verify-phase4-liveness.sh
fi

test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7
phase5_tests=(
  test_1_initialize_and_permanently_lock
  test_2_reject_duplicate_initialization
  test_3_add_and_permanently_lock
  test_4_reject_canonical_account_substitution
  test_5_atomic_rollback
  test_6_compounding_configuration_and_fee_behavior
  test_7_permanent_liquidity_cannot_be_removed
)
test "${#phase5_tests[@]}" -eq 7
test "$(
  printf '%s\n' "${phase5_tests[@]}" | sort -u | wc -l | tr -d ' '
)" -eq 7
for test_name in "${phase5_tests[@]}"; do
  test "$(
    rg -c "^fn ${test_name}\\(\\) \\{$" tests/src/meteora_integration.rs
  )" -eq 1
done
! rg -q 'prepare_case\(' tests/src/meteora_integration.rs
assert_suite_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"

CARGO_NET_OFFLINE=true "$anchor_cli" build --ignore-keys
cmp target/idl/alignment_liquidity.json idls/alignment_liquidity.json

cp_amm_idl="idls/cp_amm.json"
test "$(wc -c < "$meteora_fixture" | tr -d '[:space:]')" -eq \
  "$meteora_fixture_size"
test "$(shasum -a 256 "$meteora_fixture" | awk '{print $1}')" = \
  "$meteora_fixture_sha256"
test "$(wc -c < "$cp_amm_idl" | tr -d '[:space:]')" -eq 153207
test "$(shasum -a 256 "$cp_amm_idl" | awk '{print $1}')" = \
  "77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7"
test "$(shasum -a 256 tests/fixtures/unsupported_token_2022_mint.json | awk '{print $1}')" = \
  "83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd"
test "$(shasum -a 256 tests/fixtures/unsupported_token_2022_badge.json | awk '{print $1}')" = \
  "bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a"
assert_suite_git_state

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

preflight_ports() {
  check_ports_available "$1" "$2" "$3" "$4" "$5"
  printf '%s_PORT_PREFLIGHT_OK\n' "$suite_marker"
}

wait_for_ports_available() {
  local attempts=240

  for _ in $(seq 1 "$attempts"); do
    if check_ports_available "$1" "$2" "$3" "$4" "$5" \
      >/dev/null 2>&1; then
      printf '%s_PORTS_RELEASED_OK\n' "$suite_marker"
      return
    fi
    sleep 0.25
  done
  if check_ports_available "$1" "$2" "$3" "$4" "$5"; then
    printf '%s_PORTS_RELEASED_OK\n' "$suite_marker"
    return
  fi
  printf '%s_PORTS_RELEASE_FAILED\n' "$suite_marker" >&2
  return 1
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

phase5_validator_pid=""
phase5_runtime_dir=""
phase5_validator_log=""
phase5_runtime_evidence_finalized=0
cleanup_phase5_validator() {
  if test -n "$phase5_validator_pid"; then
    kill "$phase5_validator_pid" 2>/dev/null || true
    wait "$phase5_validator_pid" 2>/dev/null || true
    phase5_validator_pid=""
  fi
}

finalize_phase5_runtime_evidence() {
  local evidence_files=()

  if test -z "$phase5_runtime_dir"; then
    return
  fi
  shopt -s nullglob
  evidence_files=(
    "$phase5_runtime_dir"/*.log
    "$phase5_runtime_dir"/*.status
  )
  shopt -u nullglob
  if test "${#evidence_files[@]}" -gt 0; then
    printf '%s_RUNTIME_EVIDENCE %s\n' \
      "$suite_marker" \
      "$phase5_runtime_dir"
    shasum -a 256 "${evidence_files[@]}"
  else
    printf '%s_RUNTIME_EVIDENCE_EMPTY %s\n' \
      "$suite_marker" \
      "$phase5_runtime_dir"
  fi
}

phase5_exit_handler() {
  local exit_code=$?

  trap - EXIT
  set +e
  cleanup_phase5_validator
  if test -n "$phase5_runtime_dir"; then
    if ! wait_for_ports_available \
      "$phase5_rpc_port" \
      "$phase5_websocket_port" \
      "$phase5_faucet_port" \
      "$phase5_gossip_port" \
      "$phase5_dynamic_ports"; then
      printf '%s_FAILURE_CLEANUP_PORTS_NOT_RELEASED\n' \
        "$suite_marker" >&2
    fi
  fi
  if test "$phase5_runtime_evidence_finalized" -eq 0; then
    finalize_phase5_runtime_evidence
  fi
  if test "$exit_code" -ne 0; then
    printf '%s_RUN_FAILED exit=%s\n' "$suite_marker" "$exit_code"
  fi
  exit "$exit_code"
}
trap phase5_exit_handler EXIT

phase5_runtime_dir="$(mktemp -d ".codex-logs/${suite_runtime_prefix}.XXXXXX")"
phase5_wallet="$phase5_runtime_dir/wallet.json"
phase5_validator_log="$phase5_runtime_dir/validator.log"
phase5_rpc_url="http://127.0.0.1:${phase5_rpc_port}"
printf '%s_RUNTIME_DIR %s\n' "$suite_marker" "$phase5_runtime_dir"

preflight_ports \
  "$phase5_rpc_port" \
  "$phase5_websocket_port" \
  "$phase5_faucet_port" \
  "$phase5_gossip_port" \
  "$phase5_dynamic_ports"
"$solana_keygen" new --no-bip39-passphrase --silent --force \
  --outfile "$phase5_wallet"
"$solana_test_validator" \
  --reset \
  --ledger "$phase5_runtime_dir/ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$phase5_rpc_port" \
  --faucet-port "$phase5_faucet_port" \
  --gossip-port "$phase5_gossip_port" \
  --dynamic-port-range "$phase5_dynamic_ports" \
  --limit-ledger-size 50000 \
  --upgradeable-program \
    EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv \
    target/deploy/alignment_liquidity.so \
    "$phase5_wallet" \
  --upgradeable-program \
    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG \
    "$meteora_fixture" \
    "$phase5_wallet" \
  --account \
    Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c \
    tests/fixtures/unsupported_token_2022_mint.json \
  --account \
    DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf \
    tests/fixtures/unsupported_token_2022_badge.json \
  >"$phase5_validator_log" 2>&1 &
phase5_validator_pid=$!

wait_for_validator \
  "$phase5_validator_pid" \
  "$phase5_rpc_url" \
  "$phase5_validator_log"

for test_name in "${phase5_tests[@]}"; do
  test_log="$phase5_runtime_dir/${test_name}.log"
  test_status="$phase5_runtime_dir/${test_name}.status"
  started_at="$(date +%s)"
  set +e
  LOCAL_VALIDATOR_RPC_URL="$phase5_rpc_url" \
  ANCHOR_WALLET="$repository_root/$phase5_wallet" \
    cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib \
      "meteora_integration::${test_name}" \
      -- --exact --nocapture --test-threads=1 >"$test_log" 2>&1
  result=$?
  set -e
  finished_at="$(date +%s)"
  printf '%s\n' "$result" >"$test_status"
  test "$result" -eq 0
  named_test_count="$(
    rg -c "^test meteora_integration::${test_name} \\.\\.\\." "$test_log" ||
      true
  )"
  result_line_count="$(
    rg -c \
      '^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out; finished in [0-9.]+s$' \
      "$test_log" ||
      true
  )"
  test "${named_test_count:-0}" -eq 1
  test "${result_line_count:-0}" -eq 1
  printf '%s_TEST name=%s exit=%s duration_seconds=%s log=%s\n' \
    "$suite_marker" \
    "$test_name" \
    "$result" \
    "$((finished_at - started_at))" \
    "$test_log"
done

if test "${ALIGNMENT_PHASE7_METRICS:-0}" = 1; then
  metrics_file="${ALIGNMENT_PHASE7_METRICS_FILE:?metric file path is required}"
  python3 - "$metrics_file" "$meteora_fixture_profile" "$suite_marker" <<'PY'
import json
import pathlib
import sys

metrics_path = pathlib.Path(sys.argv[1])
profile = sys.argv[2]
marker = sys.argv[3]
expected = {
    "secure_config_bootstrap",
    "permissionless_token2022_initialization",
    "prefunded_initialization",
    "normal_add_and_lock",
    "surplus_add_and_lock",
    "badge_required_initialization",
    "post_swap_add_and_lock",
}
rows = [
    json.loads(line)
    for line in metrics_path.read_text().splitlines()
    if line.strip()
]
profile_rows = [row for row in rows if row["fixture_profile"] == profile]
assert len(profile_rows) == len(expected)
assert {row["scenario"] for row in profile_rows} == expected
assert len({row["scenario"] for row in profile_rows}) == len(expected)
for row in profile_rows:
    assert row["requested_compute_units"] == 1_400_000
    assert row["consumed_compute_units"] > 0
    assert row["remaining_compute_units"] == (
        row["requested_compute_units"] - row["consumed_compute_units"]
    )
    assert row["compute_headroom_bps"] == (
        row["remaining_compute_units"] * 10_000
        // row["requested_compute_units"]
    )
    assert row["remaining_compute_units"] >= 140_000
    assert row["compute_headroom_bps"] >= 1_000
    assert row["compute_headroom_passed"] is True
    assert row["transaction_size_ceiling"] == 1_232
    assert row["transaction_size"] > 0
    assert row["remaining_bytes"] == (
        row["transaction_size_ceiling"] - row["transaction_size"]
    )
    assert row["size_headroom_bps"] == (
        row["remaining_bytes"] * 10_000
        // row["transaction_size_ceiling"]
    )
    assert row["remaining_bytes"] * 100 >= 1_232 * 5
    assert row["size_headroom_bps"] >= 500
    assert row["size_headroom_passed"] is True
    assert row["headroom_passed"] is True
    assert row["static_account_count"] > 0
    assert row["signer_count"] > 0
    assert row["writable_account_count"] > 0
    assert row["instruction_count"] > 0
    assert row["slot"] > 0
    assert row["program_id"] == "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv"
    assert row["subject"]
    assert row["signature"]
print(f"{marker}_SEVEN_METRICS_OK path={metrics_path}")
PY
fi

cleanup_phase5_validator
wait_for_ports_available \
  "$phase5_rpc_port" \
  "$phase5_websocket_port" \
  "$phase5_faucet_port" \
  "$phase5_gossip_port" \
  "$phase5_dynamic_ports"
assert_suite_git_state

printf '%s_COMMIT %s\n' "$suite_marker" "$suite_commit"
printf '%s_TREE %s\n' "$suite_marker" "$suite_tree"
printf '%s_AUTHOR %s\n' "$suite_marker" "$expected_git_identity"
printf '%s_COMMITTER %s\n' "$suite_marker" "$expected_git_identity"
if test "$meteora_fixture_profile" = source; then
  printf 'PHASE5_SOURCE_FIXTURE_COMMIT %s\n' \
    "bdd8a1e355f484b3cff131578a662c560b97b72f"
  printf 'PHASE5_SOURCE_FIXTURE_TREE %s\n' \
    "7102a49d2324e84ac7c339b7f55e7d156b2dea72"
else
  printf 'PHASE6_DEPLOYED_CAPTURE_SLOT %s\n' "435283743"
  printf 'PHASE6_DEPLOYED_DEPLOYMENT_SLOT %s\n' "428936648"
  printf 'PHASE6_DEPLOYED_PROGRAMDATA %s\n' \
    "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH"
  printf 'PHASE6_DEPLOYED_UPGRADE_AUTHORITY %s\n' \
    "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd"
fi
shasum -a 256 \
  "$meteora_fixture" \
  "$cp_amm_idl" \
  tests/fixtures/unsupported_token_2022_mint.json \
  tests/fixtures/unsupported_token_2022_badge.json \
  scripts/verify-phase5-source-suite.sh \
  tests/src/meteora_integration.rs \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
finalize_phase5_runtime_evidence
phase5_runtime_evidence_finalized=1
assert_suite_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"
trap - EXIT
printf '%s_SEVEN_TEST_SUITE_OK\n' "$suite_marker"
