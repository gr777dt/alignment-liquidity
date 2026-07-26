#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
test -z "${PYTHONOPTIMIZE:-}"

git ls-files --error-unmatch RELEASE.md >/dev/null
git ls-files --error-unmatch scripts/verify-phase10-release.sh >/dev/null
test -z "$(
  git ls-files |
    rg '(^|/)(canary-authority|phase10-canary-authority|authority)\.json$' ||
    true
)"

primary_canary_commit="172767fd38f83c8ec7e9f009f3d2d79714215bc4"
primary_canary_tree="5a3cc0845ee3ab1c50213b98ca3759bb420e7494"
if git cat-file -e "${primary_canary_commit}^{commit}" 2>/dev/null; then
  test "$(git show -s --format=%T "$primary_canary_commit")" = \
    "$primary_canary_tree"
  git merge-base --is-ancestor "$primary_canary_commit" HEAD
  printf 'PHASE10_RELEASE_CANARY_HISTORY_OK\n'
else
  test "$(git rev-parse --is-shallow-repository)" = "true"
  printf 'PHASE10_RELEASE_CANARY_HISTORY_SHALLOW\n'
fi

python3 - \
  "${PHASE10_METRICS_SUMMARY:-}" \
  "${PHASE10_CANARY_RESULT:-}" <<'PY'
import hashlib
import json
import pathlib
import platform
import re
import subprocess
import sys

BASE58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def decode_base58(value):
    assert value
    number = 0
    for character in value:
        assert character in BASE58_ALPHABET
        number = number * 58 + BASE58_ALPHABET.index(character)
    body = (
        number.to_bytes((number.bit_length() + 7) // 8, "big")
        if number
        else b""
    )
    leading_zeroes = len(value) - len(value.lstrip("1"))
    return (b"\0" * leading_zeroes) + body


def assert_pubkey(value):
    assert len(decode_base58(value)) == 32


def assert_signature(value):
    assert len(decode_base58(value)) == 64


def assert_git_object(value):
    assert re.fullmatch(r"[0-9a-f]{40}", value)


def assert_sha256(value):
    assert re.fullmatch(r"[0-9a-f]{64}", value)


repository = pathlib.Path.cwd()
release_path = repository / "RELEASE.md"
idl_path = repository / "idls/alignment_liquidity.json"
target_idl_path = repository / "target/idl/alignment_liquidity.json"
elf_path = repository / "target/deploy/alignment_liquidity.so"
fee_source_path = (
    repository
    / "programs/alignment-liquidity/src/features/meteora/fee.rs"
)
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

boolean_paths = {
    ("candidate", "publication_authorized"),
    ("candidate", "hosted_final_verification_pending"),
    ("pool_configuration", "dynamic_fee_stored_fields_all_zero"),
    ("pool_configuration", "has_alpha_vault"),
    ("authorities", "local_canary_operational_authority", "production_authority"),
    ("expected_success", "source_debits_are_measured"),
    ("expected_success", "launch_cumulative_wsol_excludes_vault_surplus"),
    ("expected_success", "vault_surplus_preserved"),
    ("local_canary", "public_cluster_config_initialized"),
}


def is_boolean_path(path):
    return path in boolean_paths or (
        len(path) == 5
        and path[0] == "instructions"
        and path[2] == "accounts"
        and type(path[3]) is int
        and path[4] in {"signer", "writable"}
    )


def validate_manifest_json_types(value, path=()):
    assert type(value) is not float
    if type(value) is bool:
        assert is_boolean_path(path)
    else:
        assert not is_boolean_path(path)
    if type(value) is dict:
        for key, child in value.items():
            validate_manifest_json_types(child, path + (key,))
    elif type(value) is list:
        for index, child in enumerate(value):
            validate_manifest_json_types(child, path + (index,))


validate_manifest_json_types(manifest)

assert set(manifest) == {
    "schema",
    "candidate",
    "programs",
    "artifacts",
    "wsol",
    "parameter_scope",
    "pool_configuration",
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

assert manifest["parameter_scope"] == {
    "operator_approved_release_values": {
        "minimum_authority_reserve_lamports": 500_000_000,
        "authority_prefunding_target_lamports": 3_000_000_000,
        "initialization_rent_ceiling_lamports": 30_000_000,
    },
    "operator_approved_instruction_args": {
        "initialize_config": ["min_authority_reserve_lamports"],
        "initialize_meteora_compounding_pool": ["max_rent_debit_lamports"],
    },
    "local_canary_only_instruction_args": {
        "initialize_meteora_compounding_pool": [
            "init_sqrt_price",
            "initial_liquidity",
            "max_base_debit",
            "max_quote_debit",
        ],
        "add_and_lock_meteora_liquidity": [
            "liquidity_delta",
            "max_base_debit",
            "max_quote_debit",
        ],
    },
    "local_canary_operational_authority": (
        "AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi"
    ),
    "production_operational_authority": (
        "deployment-time Alignment Controller authority PDA public key"
    ),
    "production_market_values": (
        "deployment-time inputs selected for the intended market within wrapper "
        "validation and operator-approved bounds"
    ),
}

assert manifest["pool_configuration"] == {
    "base_trading_fee_bps": 25,
    "fee_denominator": 1_000_000_000,
    "base_fee_numerator": 2_500_000,
    "base_fee_mode": "FeeTimeSchedulerLinear",
    "base_fee_mode_value": 0,
    "number_of_period": 0,
    "period_frequency": 0,
    "reduction_factor": 0,
    "collect_fee_mode": 2,
    "collect_fee_mode_name": "Compounding",
    "compounding_fee_bps": 10_000,
    "dynamic_fee_input": None,
    "dynamic_fee_stored_fields_all_zero": True,
    "activation_type": "Timestamp",
    "activation_type_value": 1,
    "activation_point_input": None,
    "activation_point_stored": "current runtime timestamp",
    "has_alpha_vault": False,
    "whitelisted_vault": "11111111111111111111111111111111",
    "sqrt_min_price": "0",
    "sqrt_max_price": "340282366920938463463374607431768211455",
    "pool_type": 1,
    "pool_type_name": "Customizable",
    "fee_version": 1,
    "layout_version": 1,
    "pool_status": 0,
    "pool_status_name": "Enable",
    "protocol_fee_percent": 20,
    "referral_fee_percent": 20,
    "base_fee_padding_u64": 0,
    "pool_fee_padding_0": 0,
    "pool_fee_padding_1": [0, 0, 0],
    "token_a_program_flag_rule": (
        "legacy SPL Token = 0; Token-2022 = 1; derived from validated "
        "base-token program"
    ),
    "token_b_program_flag": 0,
}
pool_configuration = manifest["pool_configuration"]
assert (
    pool_configuration["base_fee_numerator"] * 10_000
    == pool_configuration["base_trading_fee_bps"]
    * pool_configuration["fee_denominator"]
)
assert int(pool_configuration["sqrt_max_price"]) == (1 << 128) - 1
assert all(
    pool_configuration[key] == 0
    for key in (
        "base_fee_mode_value",
        "number_of_period",
        "period_frequency",
        "reduction_factor",
        "pool_status",
        "base_fee_padding_u64",
        "pool_fee_padding_0",
    )
)
assert pool_configuration["pool_fee_padding_1"] == [0, 0, 0]
fee_source = fee_source_path.read_text()
for source_literal in (
    "pub const BASE_TRADING_FEE_BPS: u64 = 25;",
    "pub const BASE_FEE_NUMERATOR: u64 = 2_500_000;",
    "pub const COMPOUNDING_FEE_BPS: u16 = 10_000;",
    "pub const COLLECT_FEE_MODE_COMPOUNDING: u8 = 2;",
    "pub const ACTIVATION_TYPE_TIMESTAMP: u8 = 1;",
    "pub const CUSTOMIZABLE_POOL_TYPE: u8 = 1;",
    "pub const CURRENT_POOL_FEE_VERSION: u8 = 1;",
    "pub const PROTOCOL_FEE_PERCENT: u8 = 20;",
    "pub const REFERRAL_FEE_PERCENT: u8 = 20;",
    "pub const LAYOUT_VERSION_V1: u8 = 1;",
    "pub const POOL_STATUS_ENABLED: u8 = 0;",
    "pub const TOKEN_PROGRAM_LEGACY_FLAG: u8 = 0;",
    "dynamic_fee: None,",
    "sqrt_min_price: 0,",
    "sqrt_max_price: u128::MAX,",
    "has_alpha_vault: false,",
    "activation_type: ACTIVATION_TYPE_TIMESTAMP,",
    "collect_fee_mode: COLLECT_FEE_MODE_COMPOUNDING,",
    "activation_point: None,",
):
    assert source_literal in fee_source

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
assert set(artifacts) == {"local_darwin_elf", "hosted_linux_elf", "idl"}
assert artifacts["local_darwin_elf"] == {
    "path": "target/deploy/alignment_liquidity.so",
    "size": 699_664,
    "sha256": "e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc",
}
assert artifacts["hosted_linux_elf"] == {
    "path": "target/deploy/alignment_liquidity.so",
    "sha256": "13bfdfc9c6c8107c3485058243d7e743cc31076a2e422866c532a384c0aa5a7e",
}
assert artifacts["idl"] == {
    "path": "idls/alignment_liquidity.json",
    "size": 29_969,
    "sha256": "ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b",
}
idl_bytes = idl_path.read_bytes()
assert target_idl_path.read_bytes() == idl_bytes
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
assert set(authorities) == {
    "config",
    "protocol_authority",
    "production_operational_authority",
    "local_canary_operational_authority",
    "funding",
}
assert authorities["config"] == {
    "address": "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a",
    "bump": 248,
    "seeds": [{"kind": "utf8", "value": "config"}],
}
assert authorities["protocol_authority"] == {
    "address": "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN",
    "bump": 255,
    "seeds": [
        {"kind": "utf8", "value": "protocol_authority"},
        {"kind": "pubkey", "source": "authorities.config.address"},
    ],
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
    "wrapper_program_data": (
        "upgradeable_loader",
        [{"kind": "pubkey", "source": "programs.wrapper"}],
    ),
    "launch": (
        "wrapper",
        [
            {"kind": "utf8", "value": "launch"},
            {"kind": "pubkey", "source": "base_mint"},
        ],
    ),
    "position_nft_mint": (
        "wrapper",
        [
            {"kind": "utf8", "value": "meteora_position_nft"},
            {"kind": "pubkey", "source": "derivations.launch.address"},
        ],
    ),
    "pool": (
        "meteora",
        [
            {"kind": "utf8", "value": "cpool"},
            {
                "kind": "pubkey",
                "source": "lexicographically_greater(base_mint,wsol.mint)",
            },
            {
                "kind": "pubkey",
                "source": "lexicographically_lesser(base_mint,wsol.mint)",
            },
        ],
    ),
    "position": (
        "meteora",
        [
            {"kind": "utf8", "value": "position"},
            {
                "kind": "pubkey",
                "source": "derivations.position_nft_mint.address",
            },
        ],
    ),
    "position_nft_account": (
        "meteora",
        [
            {"kind": "utf8", "value": "position_nft_account"},
            {
                "kind": "pubkey",
                "source": "derivations.position_nft_mint.address",
            },
        ],
    ),
    "base_vault": (
        "meteora",
        [
            {"kind": "utf8", "value": "token_vault"},
            {"kind": "pubkey", "source": "base_mint"},
            {"kind": "pubkey", "source": "derivations.pool.address"},
        ],
    ),
    "wsol_vault": (
        "meteora",
        [
            {"kind": "utf8", "value": "token_vault"},
            {"kind": "pubkey", "source": "wsol.mint"},
            {"kind": "pubkey", "source": "derivations.pool.address"},
        ],
    ),
    "base_badge": (
        "meteora",
        [
            {"kind": "utf8", "value": "token_badge"},
            {"kind": "pubkey", "source": "base_mint"},
        ],
    ),
    "wsol_badge": (
        "meteora",
        [
            {"kind": "utf8", "value": "token_badge"},
            {"kind": "pubkey", "source": "wsol.mint"},
        ],
    ),
    "pool_authority": (
        "meteora",
        [{"kind": "utf8", "value": "pool_authority"}],
    ),
    "event_authority": (
        "meteora",
        [{"kind": "utf8", "value": "__event_authority"}],
    ),
    "base_source_ata": (
        "associated_token",
        [
            {
                "kind": "pubkey",
                "source": "authorities.protocol_authority.address",
            },
            {"kind": "pubkey", "source": "base_token_program"},
            {"kind": "pubkey", "source": "base_mint"},
        ],
    ),
    "wsol_source_ata": (
        "associated_token",
        [
            {
                "kind": "pubkey",
                "source": "authorities.protocol_authority.address",
            },
            {"kind": "pubkey", "source": "programs.legacy_token"},
            {"kind": "pubkey", "source": "wsol.mint"},
        ],
    ),
}
assert set(manifest["derivations"]) == set(expected_derivations)
for name, (program, seeds) in expected_derivations.items():
    derivation = manifest["derivations"][name]
    assert derivation["program"] == program
    assert derivation["seeds"] == seeds
    expected_keys = {"program", "seeds"}
    if name in {
        "wrapper_program_data",
        "wsol_badge",
        "pool_authority",
        "event_authority",
    }:
        expected_keys |= {"bump", "address"}
    elif name == "wsol_source_ata":
        expected_keys.add("address")
    assert set(derivation) == expected_keys
assert {
    name: manifest["derivations"][name]["bump"]
    for name in (
        "wrapper_program_data",
        "wsol_badge",
        "pool_authority",
        "event_authority",
    )
} == {
    "wrapper_program_data": 255,
    "wsol_badge": 255,
    "pool_authority": 254,
    "event_authority": 255,
}
assert manifest["derivations"]["wsol_source_ata"]["address"] == (
    "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK"
)
assert manifest["derivations"]["wrapper_program_data"]["address"] == programs[
    "wrapper_program_data"
]
assert manifest["derivations"]["wsol_badge"]["address"] == manifest["wsol"][
    "badge_sentinel"
]
assert manifest["derivations"]["pool_authority"]["address"] == programs[
    "meteora_pool_authority"
]
assert manifest["derivations"]["event_authority"]["address"] == programs[
    "meteora_event_authority"
]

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
    assert set(release_instruction) == {"accounts", "args"}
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
    assert all(
        set(argument) == {"name", "type", "value"}
        for argument in release_instruction["args"]
    )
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
parameter_scope = manifest["parameter_scope"]
release_values = parameter_scope["operator_approved_release_values"]
assert release_values == {
    "minimum_authority_reserve_lamports": funding["minimum_reserve_lamports"],
    "authority_prefunding_target_lamports": funding["prefunding_target_lamports"],
    "initialization_rent_ceiling_lamports": funding[
        "initialization_rent_ceiling_lamports"
    ],
}
assert parameter_scope["production_operational_authority"] == release_args[
    "initialize_config"
]["operational_authority"]
assert parameter_scope["local_canary_operational_authority"] == canary_authority[
    "public_key"
]
assert int(
    release_args["initialize_config"]["min_authority_reserve_lamports"]
) == release_values["minimum_authority_reserve_lamports"]
assert int(
    release_args["initialize_meteora_compounding_pool"][
        "max_rent_debit_lamports"
    ]
) == release_values["initialization_rent_ceiling_lamports"]
assert set(
    parameter_scope["operator_approved_instruction_args"]["initialize_config"]
) == {"min_authority_reserve_lamports"}
assert set(
    parameter_scope["operator_approved_instruction_args"][
        "initialize_meteora_compounding_pool"
    ]
) == {"max_rent_debit_lamports"}
assert set(
    parameter_scope["local_canary_only_instruction_args"][
        "initialize_meteora_compounding_pool"
    ]
) == set(release_args["initialize_meteora_compounding_pool"]) - {
    "max_rent_debit_lamports"
}
assert set(
    parameter_scope["local_canary_only_instruction_args"][
        "add_and_lock_meteora_liquidity"
    ]
) == set(release_args["add_and_lock_meteora_liquidity"])

idl_types = {item["name"]: item["type"] for item in idl["types"]}
idl_events = {event["name"]: event for event in idl["events"]}
assert set(manifest["events"]) == {
    "MeteoraPoolInitialized",
    "MeteoraLiquidityAddedAndLocked",
}
for name, release_event in manifest["events"].items():
    assert set(release_event) == {"discriminator", "fields"}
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
assert set(diagnostics) == {"error_count", "first_code", "last_code", "primary"}
errors = idl["errors"]
assert len(errors) == diagnostics["error_count"] == 83
assert [error["code"] for error in errors] == list(range(6000, 6083))
assert errors[0]["code"] == diagnostics["first_code"] == 6000
assert errors[-1]["code"] == diagnostics["last_code"] == 6082
error_pairs = {(error["code"], error["name"]) for error in errors}
assert diagnostics["primary"] == [
    {"code": 6000, "name": "Unauthorized"},
    {"code": 6029, "name": "InsufficientAuthorityLamports"},
    {"code": 6030, "name": "AuthorityReserveViolated"},
    {"code": 6031, "name": "RentDebitExceeded"},
    {"code": 6042, "name": "MeteoraPoolAlreadyInitialized"},
    {"code": 6055, "name": "BaseDebitExceeded"},
    {"code": 6056, "name": "QuoteDebitExceeded"},
    {"code": 6059, "name": "PermanentLockMismatch"},
    {"code": 6060, "name": "UnlockedLiquidityRemains"},
    {"code": 6072, "name": "InvalidWsolMint"},
    {"code": 6073, "name": "InvalidWsolTokenProgram"},
    {"code": 6074, "name": "InvalidWsolDecimals"},
    {"code": 6076, "name": "InvalidTokenOrientation"},
    {"code": 6080, "name": "InvalidWsolNativeAccountState"},
    {"code": 6081, "name": "VaultDeficit"},
    {"code": 6082, "name": "VaultSurplusChanged"},
]
for error in diagnostics["primary"]:
    assert (error["code"], error["name"]) in error_pairs

envelope = manifest["resource_envelope"]
assert set(envelope) == {
    "compute_budget_recommendation",
    "transaction_size_ceiling",
    "minimum_compute_headroom_bps",
    "minimum_size_headroom_bps",
    "scenarios",
}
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
assert canary == {
    "network": "local Agave only",
    "public_cluster_config_initialized": False,
    "fixture_profile": "deployed",
    "evidence_commit": "172767fd38f83c8ec7e9f009f3d2d79714215bc4",
    "evidence_tree": "5a3cc0845ee3ab1c50213b98ca3759bb420e7494",
    "authority": "AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi",
    "config": "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a",
    "protocol_authority": "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN",
    "base_mint": "5WcE8o73vmsSZXeeWTLm3ty3fAJKCnBWRF6VuKUme5nu",
    "launch": "H9Y1C6cEy7xUJsxJvxedDRBVpoQjCqVE29gUnSFrcBJ7",
    "pool": "91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs",
    "position": "HZF9egPqGUmLF52an66y6BajqE1Zqb1Fn3MGnvahEP6o",
    "position_nft_mint": "HtQUFwadbsiVvKHtv5QdXhocM6UN4WzyGetPoq3LEHzh",
    "position_nft_account": "BpUkMz72PHKGZA9enXVWGr4JYjyeuLEVtEWJmCgdWyUH",
    "base_source": "4FZ4HRqzomSBSooMTu8v63D7EGzJ5LtY8xytd8EAo6nd",
    "wsol_source": "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK",
    "base_vault": "9yznZPQRVzYmcAbRQ3DDwRpqqgcR21HhP6HAK4EmAhjZ",
    "wsol_vault": "75tUCEediusSBwkjbao8ruiPNKDu3PNngSaficrnAhYA",
    "initialization_signature": (
        "NUGADrTNKiWQ1p6kwbsDuDzBQK6YaqqAN81SjE4rLENztKU5tSnTp4DodHu6Cu"
        "6hQedNu6ZqnZVZfN2qSn2XmWb"
    ),
    "initialization_slot": 20,
    "add_signature": (
        "65AJijtVUMKmsDDAg7s6n1pvvYqHoQvquXS4CrXJf8K3hdvPrBrcieeZxxbCFi"
        "51fFKyaGdsPS4GsAsuCKRhcLZY"
    ),
    "add_slot": 21,
    "measured_rent_debit_lamports": 22_606_080,
    "authority_after_lamports": 2_977_393_920,
    "initialization_base_debit": 1_000_000,
    "initialization_wsol_debit": 1_000_000,
    "add_base_debit": 10_000,
    "add_wsol_debit": 10_000,
    "final_locked_liquidity": "18629366840039276176998400",
    "primary_log_sha256": (
        "bab9b1e5de9cd365f0a43c98df90240cd54c38e76785b9d2ff10045bb16c3d17"
    ),
    "validator_log_sha256": (
        "47c6edfec07123f786c3ee537a0f0bb9688da8a4a6f9b1c93ac4cc25226b3603"
    ),
    "test_log_sha256": (
        "a0ab379e7421f7bc63d38b52f62a041dd81867e9f78b2fa1f0173481aa0b8332"
    ),
    "status_sha256": (
        "9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa"
    ),
}
assert canary["authority"] == canary_authority["public_key"]
assert canary["config"] == authorities["config"]["address"]
assert canary["protocol_authority"] == authorities["protocol_authority"]["address"]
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
assert type(canary["public_cluster_config_initialized"]) is bool
for key in (
    "initialization_slot",
    "add_slot",
    "measured_rent_debit_lamports",
    "authority_after_lamports",
    "initialization_base_debit",
    "initialization_wsol_debit",
    "add_base_debit",
    "add_wsol_debit",
):
    assert type(canary[key]) is int
assert_git_object(canary["evidence_commit"])
assert_git_object(canary["evidence_tree"])
for key in (
    "authority",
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
):
    assert_pubkey(canary[key])
assert_signature(canary["initialization_signature"])
assert_signature(canary["add_signature"])
for key in (
    "primary_log_sha256",
    "validator_log_sha256",
    "test_log_sha256",
    "status_sha256",
):
    assert_sha256(canary[key])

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

fresh_canary_result = sys.argv[2]
fresh_canary_validated = False
if fresh_canary_result:
    result_path = pathlib.Path(fresh_canary_result)
    assert result_path.is_file()
    assert not result_path.is_symlink()
    result = json.loads(result_path.read_text())
    assert set(result) == {
        "schema",
        "candidate_commit",
        "candidate_tree",
        "network",
        "public_cluster_config_initialized",
        "fixture_profile",
        "private_key_material_present",
        "wrapper_program",
        "meteora_program",
        "fixture_capture_slot",
        "fixture_sha256",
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
    assert result["schema"] == "alignment-liquidity-phase10-local-canary-v1"
    assert_git_object(result["candidate_commit"])
    assert_git_object(result["candidate_tree"])
    assert result["candidate_commit"] == subprocess.check_output(
        ["git", "rev-parse", "HEAD"], text=True
    ).strip()
    assert result["candidate_tree"] == subprocess.check_output(
        ["git", "rev-parse", "HEAD^{tree}"], text=True
    ).strip()
    assert result["network"] == "local Agave only"
    assert result["public_cluster_config_initialized"] is False
    assert result["fixture_profile"] == "deployed"
    assert result["private_key_material_present"] is False
    assert type(result["public_cluster_config_initialized"]) is bool
    assert type(result["private_key_material_present"]) is bool
    assert result["wrapper_program"] == programs["wrapper"]
    assert result["meteora_program"] == programs["meteora"]
    assert result["fixture_capture_slot"] == fixture["capture_slot"]
    assert result["fixture_sha256"] == fixture["sha256"]
    assert result["reserve_lamports"] == funding["minimum_reserve_lamports"]
    assert result["prefunding_target_lamports"] == funding[
        "prefunding_target_lamports"
    ]
    assert result["rent_ceiling_lamports"] == funding[
        "initialization_rent_ceiling_lamports"
    ]
    assert 0 < result["measured_rent_debit_lamports"] <= result[
        "rent_ceiling_lamports"
    ]
    assert result["authority_after_lamports"] == (
        result["prefunding_target_lamports"]
        - result["measured_rent_debit_lamports"]
    )
    assert result["authority_after_lamports"] >= result["reserve_lamports"]
    assert result["initialization_base_debit"] == int(success["initial_base_debit"])
    assert result["initialization_wsol_debit"] == int(success["initial_wsol_debit"])
    assert result["add_base_debit"] == int(success["later_base_debit"])
    assert result["add_wsol_debit"] == int(success["later_wsol_debit"])
    assert result["final_locked_liquidity"] == success[
        "final_permanently_locked_liquidity"
    ]
    assert result["config"] == authorities["config"]["address"]
    assert result["protocol_authority"] == authorities["protocol_authority"]["address"]
    assert result["wsol_source"] == manifest["derivations"]["wsol_source_ata"][
        "address"
    ]
    for key in (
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
    ):
        assert result[key] == canary[key]
    for key in (
        "authority",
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
    ):
        assert_pubkey(result[key])
    assert_signature(result["initialization_signature"])
    assert_signature(result["add_signature"])
    assert result["initialization_slot"] > 0
    assert result["add_slot"] >= result["initialization_slot"]
    for key in (
        "fixture_capture_slot",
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
    ):
        assert type(result[key]) is int
    assert type(result["final_locked_liquidity"]) is str
    assert_sha256(result["fixture_sha256"])
    fresh_canary_validated = True

print(
    "PHASE10_RELEASE_MANIFEST_OK "
    f"platform={system} elf_sha256={elf_sha256} "
    f"idl_sha256={artifacts['idl']['sha256']} "
    f"canary_rent_debit={canary['measured_rent_debit_lamports']} "
    f"fresh_canary_result={str(fresh_canary_validated).lower()}"
)
PY

release_hash_inputs=(
  RELEASE.md
  scripts/verify-phase10-release.sh
  target/deploy/alignment_liquidity.so
  target/idl/alignment_liquidity.json
  idls/alignment_liquidity.json
  programs/alignment-liquidity/src/features/meteora/fee.rs
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so
)
if test -n "${PHASE10_CANARY_RESULT:-}"; then
  release_hash_inputs+=("$PHASE10_CANARY_RESULT")
fi
shasum -a 256 "${release_hash_inputs[@]}"
printf 'PHASE10_RELEASE_PACKAGE_OK\n'
