#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
mkdir -p .codex-logs
test -z "${PYTHONOPTIMIZE:-}"

assert_sha256() {
  local expected="$1"
  local artifact_path="$2"
  local actual
  actual="$(shasum -a 256 "$artifact_path" | cut -d ' ' -f 1)"
  test "$actual" = "$expected"
  printf 'SHA256_OK %s %s\n' "$artifact_path" "$actual"
}

assert_size() {
  local expected="$1"
  local artifact_path="$2"
  local actual
  actual="$(wc -c < "$artifact_path" | tr -d '[:space:]')"
  test "$actual" = "$expected"
  printf 'SIZE_OK %s %s\n' "$artifact_path" "$actual"
}

wsol_prefix="tests/fixtures/snapshots/wsol-mainnet-finalized-435282892"
meteora_prefix="tests/fixtures/snapshots/meteora-mainnet-finalized-435283743"
deployed_elf="tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so"
source_elf="tests/fixtures/cp_amm.so"
source_idl="idls/cp_amm.json"

assert_sha256 \
  490f0e4fc4dd9ab0b48d7a60d689b12fde32b822ad1b535eb668c6d4cfcde197 \
  Cargo.lock
assert_sha256 \
  aa117c4818e5fcfcb36ab41fbb7040c01220c3ecfd53b6a7dbca729f5345b178 \
  tests/Cargo.toml
assert_sha256 \
  03ff9af80bf6d5bb370ec9b039058e57012eaa05d63884d04b0d4fd2595c9438 \
  tests/src/bin/decode_wsol_snapshot.rs
assert_sha256 \
  f1723e0827a1ecdd457634100d8633586c0bf7f0c74a686ffe8c321ffd280936 \
  "${wsol_prefix}.request.json"
assert_sha256 \
  4b164f0112f2e6b1727fed8659d775046393038a60e687ae246b98eee5ec3a33 \
  "${wsol_prefix}.response.json"
assert_sha256 \
  b3fc526340993ff3721536919f53f3d37db31da569af3817fe2db3accfafd631 \
  "${wsol_prefix}.decoded.json"

jq -e '
  .jsonrpc == "2.0"
  and .id == 1
  and .method == "getMultipleAccounts"
  and .params[0] == [
    "So11111111111111111111111111111111111111112",
    "8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP"
  ]
  and .params[1].encoding == "base64"
  and .params[1].commitment == "finalized"
' "${wsol_prefix}.request.json" >/dev/null

jq -e '
  .rpc.context.slot == 435282892
  and .rpc.context.apiVersion == "4.1.0"
  and .wsolMint.address == "So11111111111111111111111111111111111111112"
  and .wsolMint.owner == "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
  and .wsolMint.dataLength == 82
  and .wsolMint.rawDataSha256
    == "b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3"
  and .wsolMint.profile.decimals == 9
  and .wsolMint.profile.initialized == true
  and .wsolMint.profile.extensions == []
  and .meteoraBadgeSentinel.address
    == "8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP"
  and .meteoraBadgeSentinel.lookupResult == "absent"
  and .wrapperDerivations.config.address
    == "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a"
  and .wrapperDerivations.config.bump == 248
  and .wrapperDerivations.protocolAuthority.address
    == "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN"
  and .wrapperDerivations.protocolAuthority.bump == 255
  and .wrapperDerivations.canonicalProtocolWsolAta.address
    == "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK"
  and .wrapperDerivations.canonicalProtocolWsolAta.bump == 255
' "${wsol_prefix}.decoded.json" >/dev/null

assert_sha256 \
  80f0a424974c3dadc970f01620d5f0780966365585fa2fd3510037207e78455e \
  tests/src/bin/decode_meteora_snapshot.rs
assert_sha256 \
  91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b \
  "${meteora_prefix}.request.json"
assert_sha256 \
  79026e6f5ad501a507997e1ceb7418a03411ef44fad33c8a08e64c4c263c65db \
  "${meteora_prefix}.response.json"
assert_sha256 \
  f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd \
  "${meteora_prefix}.program-show.json"
assert_sha256 \
  bcfb0f59778444303d0a1c6dedb812d91b769538fdd00b2125b085e66c20e111 \
  "${meteora_prefix}.decoded.json"
assert_sha256 \
  16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb \
  "$deployed_elf"
assert_size 2174352 "$deployed_elf"

jq -e '
  .rpc.context.slot == 435283743
  and .rpc.context.apiVersion == "4.1.0"
  and .program.address == "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG"
  and .program.executable == true
  and .canonicalProgramData.address
    == "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH"
  and .canonicalProgramData.bump == 253
  and .canonicalProgramData.decodedProgramLinkMatchesDerivedAddress == true
  and .programData.deploymentSlot == "428936648"
  and .programData.upgradeAuthority
    == "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd"
  and .programData.metadataLength == 45
  and .elf.size == 2174352
  and .elf.sha256
    == "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
  and .independentCliCrossCheck.byteIdenticalToResponseExtraction == true
  and .sourceFixture.byteIdenticalToLiveElf == false
  and .sourceFixture.firstDifferingByteOneBased == 41
  and .sourceFixture.sizeDeltaLiveMinusSource == 650632
' "${meteora_prefix}.decoded.json" >/dev/null

assert_sha256 \
  b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63 \
  "$source_elf"
assert_size 1523720 "$source_elf"
assert_sha256 \
  77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7 \
  "$source_idl"
assert_size 153207 "$source_idl"
assert_sha256 \
  83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd \
  tests/fixtures/unsupported_token_2022_mint.json
assert_sha256 \
  bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a \
  tests/fixtures/unsupported_token_2022_badge.json

cargo +1.93.0 fmt --all -- --check
cargo +1.93.0 test --locked -p alignment-liquidity-tests \
  --bin decode_wsol_snapshot
cargo +1.93.0 test --locked -p alignment-liquidity-tests \
  --bin decode_meteora_snapshot

regeneration_dir="$(mktemp -d .codex-logs/v3-phase2-regeneration.XXXXXX)"
cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
  --bin decode_wsol_snapshot -- "${wsol_prefix}.response.json" \
  > "$regeneration_dir/wsol-decoded.json"
cmp "${wsol_prefix}.decoded.json" "$regeneration_dir/wsol-decoded.json"

printf '%s\n' \
  'solana-cli 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)' \
  > "$regeneration_dir/solana-version.txt"
cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
  --bin decode_meteora_snapshot -- \
  --request "${meteora_prefix}.request.json" \
  --response "${meteora_prefix}.response.json" \
  --program-show "${meteora_prefix}.program-show.json" \
  --cli-dump "$deployed_elf" \
  --cli-version-file "$regeneration_dir/solana-version.txt" \
  --source-elf "$source_elf" \
  --elf-output "$regeneration_dir/deployed.so" \
  --decoded-output "$regeneration_dir/meteora-decoded.json" \
  --captured-at-utc "2026-07-26T06:46:57Z"
cmp "$deployed_elf" "$regeneration_dir/deployed.so"
cmp \
  <(
    jq -S '
      del(
        .elf.path,
        .independentCliCrossCheck.cliDumpPath,
        .independentCliCrossCheck.cliVersionPath
      )
    ' "${meteora_prefix}.decoded.json"
  ) \
  <(
    jq -S '
      del(
        .elf.path,
        .independentCliCrossCheck.cliDumpPath,
        .independentCliCrossCheck.cliVersionPath
      )
    ' "$regeneration_dir/meteora-decoded.json"
  )

cargo +1.93.0 test --locked -p alignment-liquidity-tests \
  --bin generate_fixtures
fixture_dir="$(mktemp -d .codex-logs/v3-phase2-fixtures.XXXXXX)"
cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
  --bin generate_fixtures -- "$fixture_dir"
for fixture_name in \
  unsupported_token_2022_mint.json \
  unsupported_token_2022_badge.json; do
  cmp "tests/fixtures/$fixture_name" "$fixture_dir/$fixture_name"
done

cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib support::

agave_bin_dir="${AGAVE_BIN_DIR:-}"
if test -z "$agave_bin_dir"; then
  agave_bin_dir="$(dirname "$(command -v solana-test-validator)")"
fi
solana_test_validator="$agave_bin_dir/solana-test-validator"
solana_keygen="$agave_bin_dir/solana-keygen"
solana_cli="$agave_bin_dir/solana"
test "$("$solana_test_validator" --version)" = \
  "solana-test-validator 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$("$solana_keygen" --version)" = \
  "solana-keygen 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
test "$("$solana_cli" --version)" = \
  "solana-cli 3.1.10 (src:7bc9c805; feat:1620780344, client:Agave)"
"$solana_test_validator" --version
"$solana_keygen" --version
"$solana_cli" --version

wsol_runtime_dir="$(mktemp -d .codex-logs/v3-phase2-wsol-runtime.XXXXXX)"
wsol_runtime_ledger="$wsol_runtime_dir/ledger"
wsol_runtime_wallet="$wsol_runtime_dir/wallet.json"
wsol_runtime_validator_log="$wsol_runtime_dir/validator.log"
wsol_runtime_rpc_port="${WSOL_RUNTIME_RPC_PORT:-32000}"
wsol_runtime_faucet_port="${WSOL_RUNTIME_FAUCET_PORT:-32001}"
wsol_runtime_gossip_port="${WSOL_RUNTIME_GOSSIP_PORT:-32002}"
wsol_runtime_dynamic_ports="${WSOL_RUNTIME_DYNAMIC_PORTS:-32003-32100}"
wsol_runtime_rpc_url="http://127.0.0.1:${wsol_runtime_rpc_port}"

python3 - \
  "$wsol_runtime_rpc_port" \
  "$wsol_runtime_faucet_port" \
  "$wsol_runtime_gossip_port" \
  "$wsol_runtime_dynamic_ports" <<'PY'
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
print("WSOL_RUNTIME_PORT_PREFLIGHT_OK")
PY

"$solana_keygen" new --no-bip39-passphrase --silent --force \
  --outfile "$wsol_runtime_wallet"
"$solana_test_validator" \
  --reset \
  --ledger "$wsol_runtime_ledger" \
  --bind-address 127.0.0.1 \
  --rpc-port "$wsol_runtime_rpc_port" \
  --faucet-port "$wsol_runtime_faucet_port" \
  --gossip-port "$wsol_runtime_gossip_port" \
  --dynamic-port-range "$wsol_runtime_dynamic_ports" \
  --limit-ledger-size 50000 \
  >"$wsol_runtime_validator_log" 2>&1 &
wsol_runtime_validator_pid=$!
cleanup_wsol_runtime() {
  kill "$wsol_runtime_validator_pid" 2>/dev/null || true
  wait "$wsol_runtime_validator_pid" 2>/dev/null || true
}
trap cleanup_wsol_runtime EXIT

wsol_runtime_ready=0
for _ in $(seq 1 80); do
  if ! kill -0 "$wsol_runtime_validator_pid" 2>/dev/null; then
    sed -n '1,160p' "$wsol_runtime_validator_log" >&2
    exit 1
  fi
  if "$solana_cli" cluster-version --url "$wsol_runtime_rpc_url" >/dev/null 2>&1; then
    wsol_runtime_ready=1
    break
  fi
  sleep 0.25
done
test "$wsol_runtime_ready" -eq 1
kill -0 "$wsol_runtime_validator_pid"
"$solana_cli" cluster-version --url "$wsol_runtime_rpc_url"
ANCHOR_WALLET="$wsol_runtime_wallet" \
LOCAL_VALIDATOR_RPC_URL="$wsol_runtime_rpc_url" \
  cargo +1.93.0 run --quiet --locked -p alignment-liquidity-tests \
    --bin verify_wsol_native_account
cleanup_wsol_runtime
trap - EXIT
printf 'WSOL_RUNTIME_VALIDATOR_LOG %s\n' "$wsol_runtime_validator_log"
shasum -a 256 "$wsol_runtime_validator_log"

cargo +1.93.0 clippy --locked -p alignment-liquidity-tests --all-targets \
  -- -D warnings

acceptance_total="$(rg -c '^- \[[ x]\] ' ACCEPTANCE.md)"
acceptance_checked="$(rg -c '^- \[x\] ' ACCEPTANCE.md || true)"
acceptance_unchecked="$(rg -c '^- \[ \] ' ACCEPTANCE.md)"
acceptance_checked="${acceptance_checked:-0}"
declared_total="$(sed -n 's/^\*\*Frozen total: \([0-9][0-9]*\) criteria\.\*\*$/\1/p' ACCEPTANCE.md)"
declared_checked="$(sed -n 's/^\*\*Completed: \([0-9][0-9]*\)\.\*\*$/\1/p' ACCEPTANCE.md)"
declared_unchecked="$(sed -n 's/^\*\*Unchecked: \([0-9][0-9]*\)\.\*\*$/\1/p' ACCEPTANCE.md)"
test "$acceptance_total" -eq 300
test "$acceptance_total" -eq "$((acceptance_checked + acceptance_unchecked))"
test "$declared_total" -eq "$acceptance_total"
test "$declared_checked" -eq "$acceptance_checked"
test "$declared_unchecked" -eq "$acceptance_unchecked"
test "$(rg -c '^#\[test\]$' tests/src/meteora_integration.rs)" -eq 7

removed_phase2_artifacts=(
  scripts/verify_phase2_evidence.sh
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so
  tests/fixtures/pump_donor_ata.json
  tests/fixtures/pump_mint.bin
  tests/fixtures/pump_mint.json
  tests/fixtures/pump_protocol_authority_ata.json
  tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.decoded.json
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.program-show.json
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.request.json
  tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json
  tests/fixtures/snapshots/pump-badge-absence-435141711.json
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.decoded.json
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.request.json
  tests/fixtures/snapshots/pump-mainnet-finalized-435141711.response.json
  tests/src/bin/verify_local_fixture_compatibility.rs
)
for removed_artifact in "${removed_phase2_artifacts[@]}"; do
  test ! -e "$removed_artifact"
  printf 'REMOVED_ARTIFACT_OK %s\n' "$removed_artifact"
done
git diff --check
printf 'PHASE2_METEORA_WSOL_EVIDENCE_OK\n'
