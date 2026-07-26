#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
mkdir -p .codex-logs
test -z "${PYTHONOPTIMIZE:-}"

source_fixture="tests/fixtures/cp_amm.so"
deployed_fixture="tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so"
request_file="tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.request.json"
response_file="tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.response.json"
decoded_file="tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.decoded.json"
program_show_file="tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.program-show.json"
cp_amm_idl="idls/cp_amm.json"
integration_harness="tests/src/meteora_integration.rs"

assert_sha256() {
  local expected="$1"
  local artifact="$2"
  local actual

  actual="$(shasum -a 256 "$artifact" | cut -d ' ' -f 1)"
  test "$actual" = "$expected"
}

tracked_artifacts=(
  scripts/verify-phase5-source-suite.sh
  scripts/verify-phase6-deployed-suite.sh
  "$source_fixture"
  "$deployed_fixture"
  "$request_file"
  "$response_file"
  "$decoded_file"
  "$program_show_file"
  "$cp_amm_idl"
  "$integration_harness"
  tests/src/bin/decode_meteora_snapshot.rs
)
for artifact in "${tracked_artifacts[@]}"; do
  git ls-files --error-unmatch "$artifact" >/dev/null
done
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"

expected_git_identity="gr777dt <302641503+gr777dt@users.noreply.github.com>"
phase6_commit="$(git rev-parse HEAD)"
phase6_tree="$(git rev-parse HEAD^{tree})"
assert_phase6_git_state() {
  test "$(git rev-parse HEAD)" = "$phase6_commit"
  test "$(git rev-parse HEAD^{tree})" = "$phase6_tree"
  test "$(git show -s --format='%an <%ae>' "$phase6_commit")" = \
    "$expected_git_identity"
  test "$(git show -s --format='%cn <%ce>' "$phase6_commit")" = \
    "$expected_git_identity"
}
assert_phase6_git_state

test "$(wc -c < "$source_fixture" | tr -d '[:space:]')" -eq 1523720
assert_sha256 \
  b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63 \
  "$source_fixture"
test "$(wc -c < "$deployed_fixture" | tr -d '[:space:]')" -eq 2174352
assert_sha256 \
  16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb \
  "$deployed_fixture"
test "$(wc -c < "$request_file" | tr -d '[:space:]')" -eq 279
assert_sha256 \
  91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b \
  "$request_file"
test "$(wc -c < "$response_file" | tr -d '[:space:]')" -eq 2899667
assert_sha256 \
  79026e6f5ad501a507997e1ceb7418a03411ef44fad33c8a08e64c4c263c65db \
  "$response_file"
test "$(wc -c < "$decoded_file" | tr -d '[:space:]')" -eq 4185
assert_sha256 \
  bcfb0f59778444303d0a1c6dedb812d91b769538fdd00b2125b085e66c20e111 \
  "$decoded_file"
test "$(wc -c < "$program_show_file" | tr -d '[:space:]')" -eq 338
assert_sha256 \
  f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd \
  "$program_show_file"
test "$(wc -c < "$cp_amm_idl" | tr -d '[:space:]')" -eq 153207
assert_sha256 \
  77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7 \
  "$cp_amm_idl"
assert_sha256 \
  b6e1c1945444e6a99bd676401c4b035a688e02698f08a681cfc74780e745d924 \
  "$integration_harness"
assert_sha256 \
  80f0a424974c3dadc970f01620d5f0780966365585fa2fd3510037207e78455e \
  tests/src/bin/decode_meteora_snapshot.rs

python3 - \
  "$request_file" \
  "$response_file" \
  "$decoded_file" \
  "$program_show_file" \
  "$source_fixture" \
  "$deployed_fixture" <<'PY'
import base64
import hashlib
import json
import pathlib
import sys

(
    request_path,
    response_path,
    decoded_path,
    program_show_path,
    source_path,
    deployed_path,
) = map(pathlib.Path, sys.argv[1:])
request = json.loads(request_path.read_text())
response = json.loads(response_path.read_text())
decoded = json.loads(decoded_path.read_text())
program_show = json.loads(program_show_path.read_text())
source = source_path.read_bytes()
deployed = deployed_path.read_bytes()

program = "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG"
programdata = "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH"
authority = "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd"
program_data_sha256 = "d89bd2858dbb1cb6a191743f008b38d58d43247b77c2a3705694aef3c0aada66"
programdata_data_sha256 = "799087473df1cc71fb95ae0eee3086deaed94264f8732c9cf479fc5af65fc2b1"

assert request["method"] == "getMultipleAccounts"
assert request["params"][0] == [program, programdata]
assert request["params"][1]["commitment"] == "finalized"
assert request["params"][1]["encoding"] == "base64"
assert response["result"]["context"] == {
    "apiVersion": "4.1.0",
    "slot": 435283743,
}
accounts = response["result"]["value"]
assert len(accounts) == 2
raw_program = base64.b64decode(accounts[0]["data"][0])
raw_programdata = base64.b64decode(accounts[1]["data"][0])
assert hashlib.sha256(raw_program).hexdigest() == program_data_sha256
assert hashlib.sha256(raw_programdata).hexdigest() == programdata_data_sha256
assert raw_programdata[45:] == deployed

assert decoded["canonicalProgramData"]["address"] == programdata
assert decoded["canonicalProgramData"]["bump"] == 253
assert decoded["programData"]["deploymentSlot"] == "428936648"
assert decoded["programData"]["upgradeAuthority"] == authority
assert decoded["programData"]["metadataLength"] == 45
assert decoded["elf"]["size"] == 2174352
assert decoded["elf"]["sha256"] == hashlib.sha256(deployed).hexdigest()
assert decoded["sourceFixture"]["firstDifferingByteOneBased"] == 41
assert decoded["sourceFixture"]["sizeDeltaLiveMinusSource"] == 650632
assert program_show["programId"] == program
assert program_show["programdataAddress"] == programdata
assert program_show["authority"] == authority
assert program_show["lastDeploySlot"] == 428936648
assert program_show["dataLen"] == 2174352

assert len(deployed) - len(source) == 650632
first_difference = next(
    index
    for index, (source_byte, deployed_byte) in enumerate(zip(source, deployed), 1)
    if source_byte != deployed_byte
)
assert first_difference == 41

print(
    "PHASE6_DEPLOYED_METADATA_OK "
    "capture_slot=435283743 deployment_slot=428936648 "
    f"programdata={programdata} authority={authority}"
)
print("PHASE6_FIXTURE_RELATION_OK first_difference=41 size_delta=650632")
PY

assert_phase6_git_state
METEORA_FIXTURE_PROFILE=source \
  bash scripts/verify-phase5-source-suite.sh
assert_phase6_git_state
METEORA_FIXTURE_PROFILE=deployed \
  bash scripts/verify-phase5-source-suite.sh
assert_phase6_git_state

assert_sha256 \
  b6e1c1945444e6a99bd676401c4b035a688e02698f08a681cfc74780e745d924 \
  "$integration_harness"
printf 'PHASE6_DUAL_FIXTURE_COMMIT %s\n' "$phase6_commit"
printf 'PHASE6_DUAL_FIXTURE_TREE %s\n' "$phase6_tree"
printf 'PHASE6_DUAL_FIXTURE_AUTHOR %s\n' "$expected_git_identity"
printf 'PHASE6_DUAL_FIXTURE_COMMITTER %s\n' "$expected_git_identity"
shasum -a 256 \
  scripts/verify-phase5-source-suite.sh \
  scripts/verify-phase6-deployed-suite.sh \
  "$source_fixture" \
  "$deployed_fixture" \
  "$request_file" \
  "$response_file" \
  "$decoded_file" \
  "$program_show_file" \
  "$cp_amm_idl" \
  "$integration_harness" \
  target/deploy/alignment_liquidity.so \
  target/idl/alignment_liquidity.json \
  idls/alignment_liquidity.json
assert_phase6_git_state
git diff HEAD --check
test -z "$(git status --porcelain --untracked-files=all)"
printf 'PHASE6_DUAL_FIXTURE_SEVEN_TEST_SUITE_OK\n'
