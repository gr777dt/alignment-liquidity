#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"

git ls-files --error-unmatch RELEASE.md >/dev/null
git ls-files --error-unmatch scripts/verify-phase10-release.sh >/dev/null
test -z "$(
  git ls-files |
    rg '(^|/)(canary-authority|phase10-canary-authority|authority)\.json$' ||
    true
)"

python3 - "${PHASE10_METRICS_SUMMARY:-}" <<'PY'
import hashlib
import json
import pathlib
import platform
import re
import sys

repository = pathlib.Path.cwd()
release_path = repository / "RELEASE.md"
idl_path = repository / "idls/alignment_liquidity.json"
elf_path = repository / "target/deploy/alignment_liquidity.so"
fixture_path = (
    repository
    / "tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so"
)

text = release_path.read_text()
begin = "<!-- PHASE10_RELEASE_MANIFEST_BEGIN -->"
end = "<!-- PHASE10_RELEASE_MANIFEST_END -->"
assert text.count(begin) == 1
assert text.count(end) == 1
payload = text.split(begin, 1)[1].split(end, 1)[0].strip()
assert payload.startswith("```json\n")
assert payload.endswith("\n```")
manifest_text = payload[len("```json\n") : -len("\n```")]
assert not re.search(r"\b(?:TODO|TBD|FIXME|PLACEHOLDER)\b", manifest_text)
manifest = json.loads(manifest_text)

assert set(manifest) == {
    "schema",
    "candidate",
    "programs",
    "artifacts",
    "wsol",
    "meteora_fixture",
    "authorities",
    "derivations",
    "instructions",
    "events",
    "expected_success",
    "diagnostics",
    "resource_envelope",
    "local_canary",
}
assert manifest["schema"] == "alignment-liquidity-meteora-wsol-release-v3.0"

candidate = manifest["candidate"]
assert candidate == {
    "identity_rule": "containing_git_commit",
    "branch": "agent/meteora-wsol-production-closure-v3",
    "phase10_base_commit": "0bab430ddb2713e7786545501ba29111ac3f8318",
    "publication_authorized": False,
    "hosted_final_verification_pending": True,
}

programs = manifest["programs"]
assert programs == {
    "wrapper": "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv",
    "wrapper_program_data": "2CC1JVv9jJB6JetMWRqLLjLEpDuHdH5bc9D1K8SssGjs",
    "meteora": "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG",
    "meteora_pool_authority": "HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC",
    "meteora_event_authority": "3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet",
    "legacy_token": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "token_2022": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
    "associated_token": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
    "system": "11111111111111111111111111111111",
    "upgradeable_loader": "BPFLoaderUpgradeab1e11111111111111111111111",
}

assert manifest["wsol"] == {
    "mint": "So11111111111111111111111111111111111111112",
    "token_program": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "decimals": 9,
    "badge_sentinel": "8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP",
    "pool_side": "token_b",
}

fixture = manifest["meteora_fixture"]
assert fixture == {
    "path": "tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so",
    "capture_slot": 435283743,
    "deployment_slot": 428936648,
    "program_data": "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH",
    "upgrade_authority": "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd",
    "size": 2174352,
    "sha256": "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb",
}
fixture_bytes = fixture_path.read_bytes()
assert len(fixture_bytes) == fixture["size"]
assert hashlib.sha256(fixture_bytes).hexdigest() == fixture["sha256"]

artifacts = manifest["artifacts"]
idl_bytes = idl_path.read_bytes()
assert len(idl_bytes) == artifacts["idl"]["size"] == 29969
assert hashlib.sha256(idl_bytes).hexdigest() == artifacts["idl"]["sha256"]
assert artifacts["idl"]["sha256"] == (
    "ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b"
)
elf_sha256 = hashlib.sha256(elf_path.read_bytes()).hexdigest()
system = platform.system()
if system == "Darwin":
    assert elf_path.stat().st_size == artifacts["local_darwin_elf"]["size"] == 699664
    assert elf_sha256 == artifacts["local_darwin_elf"]["sha256"]
elif system == "Linux":
    assert elf_sha256 == artifacts["hosted_linux_elf"]["sha256"]
else:
    raise AssertionError(f"unsupported release-verification platform: {system}")

authorities = manifest["authorities"]
assert authorities["config"] == {
    "address": "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a",
    "bump": 248,
    "seeds": ["config"],
}
assert authorities["protocol_authority"] == {
    "address": "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN",
    "bump": 255,
    "seeds": ["protocol_authority"],
}
production_authority = authorities["production_operational_authority"]
assert production_authority == {
    "source": "deployment-time Alignment Controller authority PDA public key",
    "literal_public_key": None,
}
canary_authority = authorities["local_canary_operational_authority"]
assert canary_authority == {
    "public_key": "AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi",
    "scope": "local-only",
    "production_authority": False,
}
funding = authorities["funding"]
assert funding == {
    "minimum_reserve_lamports": 500000000,
    "prefunding_target_lamports": 3000000000,
    "initialization_rent_ceiling_lamports": 30000000,
    "required_floor_lamports": 530000000,
    "funding_margin_lamports": 2470000000,
}
assert funding["required_floor_lamports"] == (
    funding["minimum_reserve_lamports"]
    + funding["initialization_rent_ceiling_lamports"]
)
assert funding["prefunding_target_lamports"] >= funding["required_floor_lamports"]
assert funding["funding_margin_lamports"] == (
    funding["prefunding_target_lamports"] - funding["required_floor_lamports"]
)

expected_derivations = {
    "launch": ("wrapper", ["launch", "base_mint"]),
    "position_nft_mint": ("wrapper", ["meteora_position_nft", "launch"]),
    "pool": (
        "meteora",
        ["cpool", "max_bytes(base_mint,wsol_mint)", "min_bytes(base_mint,wsol_mint)"],
    ),
    "position": ("meteora", ["position", "position_nft_mint"]),
    "position_nft_account": (
        "meteora",
        ["position_nft_account", "position_nft_mint"],
    ),
    "base_vault": ("meteora", ["token_vault", "base_mint", "pool"]),
    "wsol_vault": ("meteora", ["token_vault", "wsol_mint", "pool"]),
    "base_badge": ("meteora", ["token_badge", "base_mint"]),
    "base_source_ata": (
        "associated_token",
        ["protocol_authority", "base_token_program", "base_mint"],
    ),
    "wsol_source_ata": (
        "associated_token",
        ["protocol_authority", "legacy_token", "wsol_mint"],
    ),
}
assert set(manifest["derivations"]) == set(expected_derivations)
for name, (program, seeds) in expected_derivations.items():
    derivation = manifest["derivations"][name]
    assert derivation["program"] == program
    assert derivation["seeds"] == seeds
assert manifest["derivations"]["wsol_source_ata"]["address"] == (
    "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK"
)

idl = json.loads(idl_bytes)
idl_instructions = {instruction["name"]: instruction for instruction in idl["instructions"]}
release_instructions = manifest["instructions"]
assert set(release_instructions) == {
    "initialize_config",
    "initialize_launch",
    "initialize_meteora_compounding_pool",
    "add_and_lock_meteora_liquidity",
}
assert set(release_instructions) == set(idl_instructions)
for name, release_instruction in release_instructions.items():
    idl_instruction = idl_instructions[name]
    idl_accounts = [
        {
            "name": account["name"],
            "signer": account.get("signer", False),
            "writable": account.get("writable", False),
        }
        for account in idl_instruction["accounts"]
    ]
    assert release_instruction["accounts"] == idl_accounts
    assert [
        {"name": argument["name"], "type": argument["type"]}
        for argument in release_instruction["args"]
    ] == idl_instruction["args"]

release_args = {
    name: {argument["name"]: argument["value"] for argument in instruction["args"]}
    for name, instruction in release_instructions.items()
}
assert release_args == {
    "initialize_config": {
        "min_authority_reserve_lamports": "500000000",
        "operational_authority": "deployment-time Alignment Controller authority PDA public key",
    },
    "initialize_launch": {},
    "initialize_meteora_compounding_pool": {
        "init_sqrt_price": "18446744073709551616",
        "initial_liquidity": "18446744073709551616000000",
        "max_base_debit": "2000000",
        "max_quote_debit": "2000000",
        "max_rent_debit_lamports": "30000000",
    },
    "add_and_lock_meteora_liquidity": {
        "liquidity_delta": "184467440737095516160000",
        "max_base_debit": "50000",
        "max_quote_debit": "50000",
    },
}

idl_types = {item["name"]: item["type"] for item in idl["types"]}
idl_events = {event["name"]: event for event in idl["events"]}
assert set(manifest["events"]) == {
    "MeteoraPoolInitialized",
    "MeteoraLiquidityAddedAndLocked",
}
for name, release_event in manifest["events"].items():
    assert release_event["discriminator"] == idl_events[name]["discriminator"]
    assert release_event["fields"] == [
        field["name"] for field in idl_types[name]["fields"]
    ]

success = manifest["expected_success"]
assert success == {
    "initial_base_debit": "1000000",
    "initial_wsol_debit": "1000000",
    "initial_permanently_locked_liquidity": "18444899399302180660838400",
    "later_base_debit": "10000",
    "later_wsol_debit": "10000",
    "later_permanently_locked_liquidity_delta": "184467440737095516160000",
    "final_permanently_locked_liquidity": "18629366840039276176998400",
    "position_count": 1,
    "unlocked_liquidity": "0",
    "vested_liquidity": "0",
    "pool_orientation": "base_token_a_wsol_token_b",
    "source_debits_are_measured": True,
    "launch_cumulative_wsol_excludes_vault_surplus": True,
    "vault_surplus_preserved": True,
}
assert int(success["final_permanently_locked_liquidity"]) == (
    int(success["initial_permanently_locked_liquidity"])
    + int(success["later_permanently_locked_liquidity_delta"])
)

diagnostics = manifest["diagnostics"]
errors = idl["errors"]
assert len(errors) == diagnostics["error_count"] == 83
assert [error["code"] for error in errors] == list(range(6000, 6083))
assert errors[0]["code"] == diagnostics["first_code"] == 6000
assert errors[-1]["code"] == diagnostics["last_code"] == 6082
error_pairs = {(error["code"], error["name"]) for error in errors}
assert len(diagnostics["primary"]) == 16
for error in diagnostics["primary"]:
    assert (error["code"], error["name"]) in error_pairs

envelope = manifest["resource_envelope"]
assert envelope["compute_budget_recommendation"] == 1400000
assert envelope["transaction_size_ceiling"] == 1232
assert envelope["minimum_compute_headroom_bps"] == 7722
assert envelope["minimum_size_headroom_bps"] == 1314
scenarios = {scenario["name"]: scenario for scenario in envelope["scenarios"]}
assert len(scenarios) == len(envelope["scenarios"]) == 7
assert scenarios == {
    "secure_config_bootstrap": {
        "name": "secure_config_bootstrap",
        "compute": 23859,
        "size": 391,
        "accounts": 7,
        "signers": 1,
        "writable": 2,
        "instructions": 2,
    },
    "permissionless_token2022_initialization": {
        "name": "permissionless_token2022_initialization",
        "compute": 312790,
        "size": 1053,
        "accounts": 24,
        "signers": 1,
        "writable": 11,
        "instructions": 7,
    },
    "prefunded_initialization": {
        "name": "prefunded_initialization",
        "compute": 318889,
        "size": 1070,
        "accounts": 24,
        "signers": 1,
        "writable": 11,
        "instructions": 8,
    },
    "normal_add_and_lock": {
        "name": "normal_add_and_lock",
        "compute": 172921,
        "size": 845,
        "accounts": 21,
        "signers": 1,
        "writable": 9,
        "instructions": 2,
    },
    "surplus_add_and_lock": {
        "name": "surplus_add_and_lock",
        "compute": 172921,
        "size": 845,
        "accounts": 21,
        "signers": 1,
        "writable": 9,
        "instructions": 2,
    },
    "badge_required_initialization": {
        "name": "badge_required_initialization",
        "compute": 273805,
        "size": 968,
        "accounts": 24,
        "signers": 1,
        "writable": 11,
        "instructions": 2,
    },
    "post_swap_add_and_lock": {
        "name": "post_swap_add_and_lock",
        "compute": 210428,
        "size": 845,
        "accounts": 21,
        "signers": 1,
        "writable": 9,
        "instructions": 2,
    },
}
for scenario in scenarios.values():
    compute_remaining = 1400000 - scenario["compute"]
    size_remaining = 1232 - scenario["size"]
    assert compute_remaining * 100 >= 1400000 * 10
    assert size_remaining * 100 >= 1232 * 5

canary = manifest["local_canary"]
assert canary["network"] == "local Agave only"
assert canary["public_cluster_config_initialized"] is False
assert canary["fixture_profile"] == "deployed"
assert canary["authority"] == canary_authority["public_key"]
assert canary["wsol_source"] == manifest["derivations"]["wsol_source_ata"]["address"]
assert 0 < canary["measured_rent_debit_lamports"] <= funding[
    "initialization_rent_ceiling_lamports"
]
assert canary["authority_after_lamports"] == (
    funding["prefunding_target_lamports"] - canary["measured_rent_debit_lamports"]
)
assert canary["authority_after_lamports"] >= funding["minimum_reserve_lamports"]
assert canary["initialization_base_debit"] == int(success["initial_base_debit"])
assert canary["initialization_wsol_debit"] == int(success["initial_wsol_debit"])
assert canary["add_base_debit"] == int(success["later_base_debit"])
assert canary["add_wsol_debit"] == int(success["later_wsol_debit"])
assert canary["final_locked_liquidity"] == success[
    "final_permanently_locked_liquidity"
]
assert canary["initialization_slot"] > 0
assert canary["add_slot"] >= canary["initialization_slot"]
for key in (
    "evidence_commit",
    "evidence_tree",
    "base_mint",
    "launch",
    "pool",
    "position",
    "position_nft_mint",
    "position_nft_account",
    "base_source",
    "base_vault",
    "wsol_vault",
    "initialization_signature",
    "add_signature",
):
    assert canary[key]
for key in (
    "primary_log_sha256",
    "validator_log_sha256",
    "test_log_sha256",
    "status_sha256",
):
    assert re.fullmatch(r"[0-9a-f]{64}", canary[key])

metrics_summary = sys.argv[1]
if metrics_summary:
    summary = json.loads(pathlib.Path(metrics_summary).read_text())
    assert len(summary) == 7
    for record in summary:
        expected = scenarios[record["scenario"]]
        for profile in ("source", "deployed"):
            row = record[profile]
            assert row["consumed_compute_units"] == expected["compute"]
            assert row["transaction_size"] == expected["size"]
            assert row["static_account_count"] == expected["accounts"]
            assert row["signer_count"] == expected["signers"]
            assert row["writable_account_count"] == expected["writable"]
            assert row["instruction_count"] == expected["instructions"]

print(
    "PHASE10_RELEASE_MANIFEST_OK "
    f"platform={system} elf_sha256={elf_sha256} "
    f"idl_sha256={artifacts['idl']['sha256']} "
    f"canary_rent_debit={canary['measured_rent_debit_lamports']}"
)
PY

shasum -a 256 \
  RELEASE.md \
  scripts/verify-phase10-release.sh \
  target/deploy/alignment_liquidity.so \
  idls/alignment_liquidity.json \
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so
printf 'PHASE10_RELEASE_PACKAGE_OK\n'
