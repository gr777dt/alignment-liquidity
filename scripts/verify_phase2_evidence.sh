#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"

assert_sha256() {
  local expected="$1"
  local artifact_path="$2"
  local actual
  actual="$(shasum -a 256 "$artifact_path" | cut -d ' ' -f 1)"
  test "$actual" = "$expected"
  printf 'SHA256_OK %s %s\n' "$artifact_path" "$actual"
}

assert_account_data_sha256() {
  local expected="$1"
  local artifact_path="$2"
  local actual
  actual="$(
    jq -r '.account.data[0]' "$artifact_path" |
      base64 -d |
      shasum -a 256 |
      cut -d ' ' -f 1
  )"
  test "$actual" = "$expected"
  printf 'ACCOUNT_DATA_SHA256_OK %s %s\n' "$artifact_path" "$actual"
}

assert_sha256 416e7f947d41567f4fffc968e3af04aae89eafeda80966a528b4459695b540b0 \
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.request.json
assert_sha256 0fa0f5eb8b7727e931de1c5e99b3d772278e79a79eb3b10206f1b618be341628 \
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.response.json
assert_sha256 d61703021b4f1fe2bc35c87960bcd0774064e6fba6a60b5dec235a49e4e52119 \
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.decoded.json
assert_sha256 64999a8fb24caf926892e4458f610273fcbc8666bdce856130662c66aed36d5d \
  tests/fixtures/pump_mint.json
assert_sha256 6fc17c1fae0fe33bcb2cf0c9e56efea6b080c625108a18bdd130fd9eb62c800b \
  tests/fixtures/pump_mint.bin
assert_sha256 64ab9f5d63aacd010338a52ec2ca0a936e7c5b2276acffc3942ec16ed8234911 \
  tests/fixtures/snapshots/pump-badge-absence-435141711.json
assert_sha256 3a6e4e687cb1bdb3d51f19ffe6921494364773f5f0ddb103cc3240e6c652198b \
  tests/src/bin/generate_fixtures.rs
assert_sha256 26b5682858bf7478e3893a6d9396ddc5096d29ca142533919c949da0cd35b374 \
  tests/fixtures/pump_protocol_authority_ata.json
assert_sha256 7eedcbda3cd17f4771be510f8b07f58d6bda0948861d8678647a38395438cfc2 \
  tests/fixtures/pump_donor_ata.json

jq -e '
  .result.context.slot == 435141711
  and .result.context.apiVersion == "4.1.0"
  and .result.value[0].owner == "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
  and .result.value[0].space == 474
  and .result.value[1] == null
' tests/fixtures/snapshots/pump-mainnet-finalized-435141711.response.json >/dev/null

jq -e '
  .compatibility.acceptedByPinnedMintInspection == false
  and .compatibility.requiresBadge == true
  and .compatibility.hasNonDisabledTransferHook == true
  and .compatibility.badgePresent == false
  and .mintAccount.baseState.decimals == 6
  and .mintAccount.baseState.mintAuthority == null
  and .mintAccount.baseState.freezeAuthority == null
  and .mintAccount.extensionTypeOrder
    == ["TransferHook", "MetadataPointer", "TokenMetadata"]
  and .mintAccount.extensions[0].state.authority
    == "DMdBa812dBW1CHVhmTyUyVcrBnSbZbfoFC7U14k4riH1"
  and .mintAccount.extensions[0].state.programId == null
  and .badgeAccount.address
    == "J6ZTErt5Lg9wT5P9o7GDnSN9eQnbQ52gAbGqTJmMMey"
  and .badgeAccount.exists == false
' tests/fixtures/snapshots/pump-mainnet-finalized-435141711.decoded.json >/dev/null

test "$(
  jq -r '.result.value[0].data[0]' \
    tests/fixtures/snapshots/pump-mainnet-finalized-435141711.response.json
)" = "$(
  jq -r '.account.data[0]' tests/fixtures/pump_mint.json
)"
cmp -s \
  <(jq -r '.account.data[0]' tests/fixtures/pump_mint.json | base64 -d) \
  tests/fixtures/pump_mint.bin

jq -e '
  .pubkey == "2HB7kwBQR1jMUfSwtMBvZxHq4uhYPnKBvLvnfxvgTtcX"
  and .account.owner == "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
  and .account.executable == false
  and .account.lamports == 2500000
  and .account.rentEpoch == 0
  and .account.space == 175
  and .account.data[1] == "base64"
' tests/fixtures/pump_protocol_authority_ata.json >/dev/null
jq -e '
  .pubkey == "AncirqJM62z6Zc4VDz227b4zu7PsAKwDPyQ8hHn1pGaV"
  and .account.owner == "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
  and .account.executable == false
  and .account.lamports == 2500000
  and .account.rentEpoch == 0
  and .account.space == 175
  and .account.data[1] == "base64"
' tests/fixtures/pump_donor_ata.json >/dev/null
assert_account_data_sha256 \
  f03cbcf987d74c47aaf681a881e54da34c8c986776149691396b75844690f672 \
  tests/fixtures/pump_protocol_authority_ata.json
assert_account_data_sha256 \
  2bb9f8eda944892603640bd356eb87380a85c84bcd29d683ca55574658163e4a \
  tests/fixtures/pump_donor_ata.json
test "$(
  jq -r '.account.data[0]' tests/fixtures/pump_protocol_authority_ata.json |
    base64 -d |
    wc -c |
    tr -d '[:space:]'
)" -eq 175
test "$(
  jq -r '.account.data[0]' tests/fixtures/pump_donor_ata.json |
    base64 -d |
    wc -c |
    tr -d '[:space:]'
)" -eq 175

mkdir -p .codex-logs
generated_fixture_dir="$(mktemp -d .codex-logs/phase2-fixture-regeneration.XXXXXX)"
cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
  --bin generate_fixtures -- "$generated_fixture_dir"
for fixture_name in \
  unsupported_token_2022_mint.json \
  unsupported_token_2022_badge.json \
  pump_protocol_authority_ata.json \
  pump_donor_ata.json; do
  cmp -s "tests/fixtures/$fixture_name" "$generated_fixture_dir/$fixture_name"
done
cargo +1.93.0 test --locked -p alignment-liquidity-tests \
  --bin generate_fixtures
printf 'PUMP_CAPTURE_AND_FIXTURE_INTEGRITY_OK\n'

assert_sha256 91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b \
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.request.json
assert_sha256 09241d6a53f5997d0c9d0e059bba836689c148f875ee3df966c1519fd2b8a3bb \
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json
assert_sha256 7437230f6d6c6f21cb9e9b70ae6d313eeb18bf06533a795b4269d9936a2e78b5 \
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.decoded.json
assert_sha256 f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd \
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.program-show.json
assert_sha256 16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb \
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so
assert_sha256 b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63 \
  tests/fixtures/cp_amm.so
assert_sha256 77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7 \
  idls/cp_amm.json
assert_sha256 7f0fe066dc6c903940f1e81b48f779f5e29e470c0efe3a40d7370aeb7e8f37f3 \
  tests/src/bin/verify_local_fixture_compatibility.rs
assert_sha256 bc8796a65574fbe7e17c0feb20a3c10a8962b1517acaeeb74607e1a86d4fee2b \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log

jq -e '
  .result.context.slot == 435141378
  and .result.context.apiVersion == "4.1.0"
  and (.result.value | length) == 2
  and .result.value[0].owner == "BPFLoaderUpgradeab1e11111111111111111111111"
  and .result.value[0].executable == true
  and .result.value[1].owner == "BPFLoaderUpgradeab1e11111111111111111111111"
  and .result.value[1].executable == false
' tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json >/dev/null

jq -e '
  .rpc.context.slot == 435141378
  and .program.linkedProgramData
    == "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH"
  and .canonicalProgramData.decodedProgramLinkMatchesDerivedAddress == true
  and .programData.deploymentSlot == "428936648"
  and .programData.upgradeAuthority
    == "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd"
  and .independentCliCrossCheck.byteIdenticalToResponseExtraction == true
  and .sourceFixture.byteIdenticalToLiveElf == false
' tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.decoded.json >/dev/null

cmp -s \
  <(
    jq -r '.result.value[1].data[0]' \
      tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json |
      base64 -d |
      tail -c +46
  ) \
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so
if cmp -s \
  tests/fixtures/cp_amm.so \
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so; then
  printf 'source and live Meteora fixtures unexpectedly match\n' >&2
  exit 1
fi
printf 'METEORA_CAPTURE_AND_DUAL_FIXTURE_INTEGRITY_OK\n'

rg -Fxq \
  'simulation_error=Some(UiTransactionError(InstructionError(1, Custom(3007))))' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
rg -Fxq \
  'simulation_log=Program log: AnchorError occurred. Error Code: AccountOwnedByWrongProgram. Error Number: 3007. Error Message: The given account is owned by a different program than expected.' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
rg -Fxq \
  'submitted_status=Some(Err(InstructionError(1, Custom(3007))))' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
rg -Fxq \
  'observed_result=custom_3007_badge_account_owner_requirement' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
rg -Fxq \
  'rollback_pool_absent=true' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
rg -Fxq \
  'compatibility_check_exit=0' \
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
printf 'LOCAL_FIXTURE_COMPATIBILITY_EVIDENCE_OK\n'

cargo +1.93.0 test --locked -p alignment-liquidity-tests \
  support::fixtures::tests::finalized_pump_snapshot_requires_the_absent_canonical_badge \
  -- --exact

test "$(rg -c '^- \[[ x]\]' ACCEPTANCE.md)" -eq 192
test "$(rg -c '^- \[x\]' ACCEPTANCE.md)" -eq 31
test "$(rg -c '^- \[ \]' ACCEPTANCE.md)" -eq 161
test "$(rg -c '^\s*#\[test\]' tests/src/meteora_integration.rs)" -eq 7
git diff --check

printf 'PHASE2_EVIDENCE_OK\n'
