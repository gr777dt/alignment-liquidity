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

test -z "${RUSTUP_TOOLCHAIN:-}"
rust_version="$(rustc +1.93.0 --version)"
cargo_version="$(cargo +1.93.0 --version)"
anchor_version="$("$anchor_cli" --version)"
validator_version="$("$solana_test_validator" --version)"
keygen_version="$("$solana_keygen" --version)"
solana_version="$("$solana_cli" --version)"
test "$rust_version" = "rustc 1.93.0 (254b59607 2026-01-19)"
test "$cargo_version" = "cargo 1.93.0 (083ac5135 2025-12-15)"
test "$anchor_version" = "anchor-cli 1.0.2"
test "$validator_version" = \
  "solana-test-validator 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$keygen_version" = \
  "solana-keygen 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$solana_version" = \
  "solana-cli 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
printf 'FINAL_TOOL_VERSION %s\n' \
  "$rust_version" \
  "$cargo_version" \
  "$anchor_version" \
  "$validator_version" \
  "$keygen_version" \
  "$solana_version"
printf 'FINAL_GATE_01_TOOL_VERSIONS_OK\n'

expected_git_identity="gr777dt <302641503+gr777dt@users.noreply.github.com>"
verification_commit="$(git rev-parse HEAD)"
verification_tree="$(git rev-parse HEAD^{tree})"
assert_git_state() {
  test "$(git rev-parse HEAD)" = "$verification_commit"
  test "$(git rev-parse HEAD^{tree})" = "$verification_tree"
  test "$(git show -s --format='%an <%ae>' "$verification_commit")" = \
    "$expected_git_identity"
  test "$(git show -s --format='%cn <%ce>' "$verification_commit")" = \
    "$expected_git_identity"
}
assert_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"
printf 'FINAL_VERIFICATION_COMMIT %s\n' "$verification_commit"
printf 'FINAL_VERIFICATION_TREE %s\n' "$verification_tree"
printf 'FINAL_GATE_02_GIT_IDENTITY_OK\n'

cargo +1.93.0 fmt --all -- --check
printf 'FINAL_GATE_03_FORMAT_OK\n'

cargo +1.93.0 fetch --locked
verification_runtime_dir="$(
  mktemp -d "$repository_root/.codex-logs/v3-final-verification.XXXXXX"
)"
cargo +1.93.0 metadata --locked --format-version 1 \
  >"$verification_runtime_dir/cargo-metadata.json"
printf 'FINAL_GATE_04_LOCKED_METADATA_OK\n'

cargo +1.93.0 check --locked --workspace --all-targets
printf 'FINAL_GATE_05_LOCKED_WORKSPACE_CHECK_OK\n'

cargo +1.93.0 build --locked --workspace --all-targets
printf 'FINAL_GATE_06_LOCKED_WORKSPACE_BUILD_OK\n'

cargo +1.93.0 clippy --locked --workspace --all-targets -- -D warnings
printf 'FINAL_GATE_07_STRICT_CLIPPY_OK\n'

cargo +1.93.0 test --locked -p alignment-liquidity --lib
printf 'FINAL_GATE_08_PROGRAM_UNIT_TESTS_OK\n'

AGAVE_BIN_DIR="$agave_bin_dir" \
  bash scripts/verify-phase2-evidence.sh
printf 'FINAL_GATE_09_FIXTURE_REGENERATION_OK\n'
printf 'FINAL_GATE_10_FIXTURE_BYTES_OK\n'
printf 'FINAL_GATE_11_WSOL_RUNTIME_OK\n'

test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7
printf 'FINAL_GATE_12_EXACT_SEVEN_TESTS_OK\n'

acceptance_total="$(rg -c '^- \[[ x]\] ' ACCEPTANCE.md)"
acceptance_checked="$(rg -c '^- \[x\] ' ACCEPTANCE.md || true)"
acceptance_unchecked="$(rg -c '^- \[ \] ' ACCEPTANCE.md)"
acceptance_checked="${acceptance_checked:-0}"
declared_total="$(
  sed -n \
    's/^\*\*Frozen total: \([0-9][0-9]*\) criteria\.\*\*$/\1/p' \
    ACCEPTANCE.md
)"
declared_checked="$(
  sed -n 's/^\*\*Completed: \([0-9][0-9]*\)\.\*\*$/\1/p' ACCEPTANCE.md
)"
declared_unchecked="$(
  sed -n 's/^\*\*Unchecked: \([0-9][0-9]*\)\.\*\*$/\1/p' ACCEPTANCE.md
)"
test "$acceptance_total" -eq 300
test "$acceptance_total" -eq "$((acceptance_checked + acceptance_unchecked))"
test "$declared_total" -eq "$acceptance_total"
test "$declared_checked" -eq "$acceptance_checked"
test "$declared_unchecked" -eq "$acceptance_unchecked"
printf 'FINAL_GATE_13_ACCEPTANCE_COUNT_OK total=%s checked=%s unchecked=%s\n' \
  "$acceptance_total" \
  "$acceptance_checked" \
  "$acceptance_unchecked"

placeholder_log="$verification_runtime_dir/placeholder-scan.log"
set +e
rg -n \
  --glob '*.rs' \
  'TODO|FIXME|todo![[:space:]]*|unimplemented![[:space:]]*|#\[ignore' \
  programs tests/src >"$placeholder_log" 2>&1
placeholder_status=$?
set -e
case "$placeholder_status" in
  0)
    cat "$placeholder_log" >&2
    printf 'behavior-affecting placeholder found\n' >&2
    exit 1
    ;;
  1)
    ;;
  *)
    cat "$placeholder_log" >&2
    printf 'placeholder scan failed with exit %s\n' "$placeholder_status" >&2
    exit "$placeholder_status"
    ;;
esac
printf 'FINAL_GATE_14_PLACEHOLDER_SCAN_OK\n'

FINAL_VERIFIER_SKIP_PHASE2=1 \
AGAVE_BIN_DIR="$agave_bin_dir" \
ANCHOR_BIN="$anchor_cli" \
  bash scripts/verify-phase3-bootstrap-wsol.sh
printf 'FINAL_GATE_15_SBF_BUILD_OK\n'
printf 'FINAL_GATE_16_SECURE_BOOTSTRAP_OK\n'

metrics_file="$verification_runtime_dir/transaction-metrics.jsonl"
: >"$metrics_file"
ALIGNMENT_PHASE7_METRICS=1 \
ALIGNMENT_PHASE7_METRICS_FILE="$metrics_file" \
FINAL_VERIFIER_SKIP_PHASE4=1 \
AGAVE_BIN_DIR="$agave_bin_dir" \
ANCHOR_BIN="$anchor_cli" \
  bash scripts/verify-phase6-deployed-suite.sh
printf 'FINAL_GATE_17_SOURCE_SUITE_OK\n'
printf 'FINAL_GATE_18_FRESH_LEDGER_RESET_OK\n'
printf 'FINAL_GATE_19_DEPLOYED_SUITE_OK\n'

metrics_summary="$verification_runtime_dir/transaction-metrics-summary.json"
python3 - "$metrics_file" "$metrics_summary" <<'PY'
import json
import pathlib
import sys

metrics_path = pathlib.Path(sys.argv[1])
summary_path = pathlib.Path(sys.argv[2])
expected_profiles = {"source", "deployed"}
expected_scenarios = {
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
assert len(rows) == len(expected_profiles) * len(expected_scenarios)
assert {row["fixture_profile"] for row in rows} == expected_profiles
for profile in expected_profiles:
    profile_rows = [row for row in rows if row["fixture_profile"] == profile]
    assert len(profile_rows) == len(expected_scenarios)
    assert {row["scenario"] for row in profile_rows} == expected_scenarios

shape_fields = (
    "transaction_size",
    "transaction_size_ceiling",
    "static_account_count",
    "signer_count",
    "writable_account_count",
    "instruction_count",
    "program_id",
    "subject",
)
summary = []
for scenario in sorted(expected_scenarios):
    scenario_rows = [row for row in rows if row["scenario"] == scenario]
    assert len(scenario_rows) == 2
    source = next(
        row for row in scenario_rows if row["fixture_profile"] == "source"
    )
    deployed = next(
        row for row in scenario_rows if row["fixture_profile"] == "deployed"
    )
    for field in shape_fields:
        assert source[field] == deployed[field]
    for row in scenario_rows:
        assert row["requested_compute_units"] == 1_400_000
        assert 0 < row["consumed_compute_units"] <= row["requested_compute_units"]
        assert row["remaining_compute_units"] == (
            row["requested_compute_units"] - row["consumed_compute_units"]
        )
        assert row["compute_headroom_bps"] == (
            row["remaining_compute_units"] * 10_000
            // row["requested_compute_units"]
        )
        assert row["remaining_compute_units"] * 100 >= 1_400_000 * 10
        assert row["compute_headroom_bps"] >= 1_000
        assert row["compute_headroom_passed"] is True
        assert row["transaction_size_ceiling"] == 1_232
        assert 0 < row["transaction_size"] <= row["transaction_size_ceiling"]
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
        assert row["signature"]
        print(
            "PHASE7_METRIC_RESULT "
            f"profile={row['fixture_profile']} "
            f"scenario={scenario} "
            f"signature={row['signature']} "
            f"slot={row['slot']} "
            f"compute={row['consumed_compute_units']}/"
            f"{row['requested_compute_units']} "
            f"compute_headroom_bps={row['compute_headroom_bps']} "
            f"size={row['transaction_size']}/"
            f"{row['transaction_size_ceiling']} "
            f"size_headroom_bps={row['size_headroom_bps']} "
            f"accounts={row['static_account_count']} "
            f"signers={row['signer_count']} "
            f"writable={row['writable_account_count']} "
            f"instructions={row['instruction_count']} "
            f"subject={row['subject']}"
        )
    summary.append(
        {
            "scenario": scenario,
            "limiting_compute_headroom_bps": min(
                row["compute_headroom_bps"] for row in scenario_rows
            ),
            "limiting_size_headroom_bps": min(
                row["size_headroom_bps"] for row in scenario_rows
            ),
            "source": source,
            "deployed": deployed,
        }
    )

summary_path.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
print(f"PHASE7_METRIC_SUMMARY_OK path={summary_path}")
PY
printf 'FINAL_GATE_20_TRANSACTION_METRICS_OK\n'
printf 'FINAL_GATE_21_HEADROOM_OK\n'

PHASE10_CANARY_SKIP_BUILD=1 \
PHASE10_METRICS_SUMMARY="$metrics_summary" \
AGAVE_BIN_DIR="$agave_bin_dir" \
ANCHOR_BIN="$anchor_cli" \
  bash scripts/verify-phase10-release-canary.sh
printf 'PHASE10_LOCAL_CANARY_GATE_OK\n'

assert_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"
printf 'FINAL_GATE_22_GIT_DIFF_OK\n'

shasum -a 256 \
  RELEASE.md \
  scripts/verify-phase10-release.sh \
  scripts/verify-phase10-release-canary.sh \
  "$verification_runtime_dir/cargo-metadata.json" \
  "$metrics_file" \
  "$metrics_summary" \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
printf 'FINAL_VERIFICATION_RUNTIME_DIR %s\n' "$verification_runtime_dir"
printf 'FINAL_GATE_23_ALL_REQUIRED_GATES_OK\n'
printf 'METEORA_WSOL_CANONICAL_VERIFICATION_OK\n'
