# Meteora Production Closure v3.0 Release and Canary Package

## Candidate identity

This package applies to the clean Git commit that contains this file on branch
`agent/meteora-wsol-production-closure-v3`. The canonical verifier prints that
literal commit as `FINAL_VERIFICATION_COMMIT` and its tree as
`FINAL_VERIFICATION_TREE`.

The recorded canary authority is local-only. It is not the production
operational authority. At deployment time, the Alignment Controller authority
PDA public key must be supplied as the `operational_authority` argument to
`initialize_config`.

## Canonical release manifest

<!-- PHASE10_RELEASE_MANIFEST_BEGIN -->
```json
{
  "schema": "alignment-liquidity-meteora-wsol-release-v3.0",
  "candidate": {
    "identity_rule": "containing_git_commit",
    "branch": "agent/meteora-wsol-production-closure-v3",
    "phase10_base_commit": "0bab430ddb2713e7786545501ba29111ac3f8318",
    "publication_authorized": false,
    "hosted_final_verification_pending": true
  },
  "programs": {
    "wrapper": "EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv",
    "wrapper_program_data": "2CC1JVv9jJB6JetMWRqLLjLEpDuHdH5bc9D1K8SssGjs",
    "meteora": "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG",
    "meteora_pool_authority": "HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC",
    "meteora_event_authority": "3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet",
    "legacy_token": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "token_2022": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
    "associated_token": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL",
    "system": "11111111111111111111111111111111",
    "upgradeable_loader": "BPFLoaderUpgradeab1e11111111111111111111111"
  },
  "artifacts": {
    "local_darwin_elf": {
      "path": "target/deploy/alignment_liquidity.so",
      "size": 699664,
      "sha256": "e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc"
    },
    "hosted_linux_elf": {
      "path": "target/deploy/alignment_liquidity.so",
      "sha256": "13bfdfc9c6c8107c3485058243d7e743cc31076a2e422866c532a384c0aa5a7e"
    },
    "idl": {
      "path": "idls/alignment_liquidity.json",
      "size": 29969,
      "sha256": "ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b"
    }
  },
  "wsol": {
    "mint": "So11111111111111111111111111111111111111112",
    "token_program": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "decimals": 9,
    "badge_sentinel": "8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP",
    "pool_side": "token_b"
  },
  "parameter_scope": {
    "operator_approved_release_values": {
      "minimum_authority_reserve_lamports": 500000000,
      "authority_prefunding_target_lamports": 3000000000,
      "initialization_rent_ceiling_lamports": 30000000
    },
    "operator_approved_instruction_args": {
      "initialize_config": [
        "min_authority_reserve_lamports"
      ],
      "initialize_meteora_compounding_pool": [
        "max_rent_debit_lamports"
      ]
    },
    "local_canary_only_instruction_args": {
      "initialize_meteora_compounding_pool": [
        "init_sqrt_price",
        "initial_liquidity",
        "max_base_debit",
        "max_quote_debit"
      ],
      "add_and_lock_meteora_liquidity": [
        "liquidity_delta",
        "max_base_debit",
        "max_quote_debit"
      ]
    },
    "local_canary_operational_authority": "AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi",
    "production_operational_authority": "deployment-time Alignment Controller authority PDA public key",
    "production_market_values": "deployment-time inputs selected for the intended market within wrapper validation and operator-approved bounds"
  },
  "pool_configuration": {
    "base_trading_fee_bps": 25,
    "fee_denominator": 1000000000,
    "base_fee_numerator": 2500000,
    "base_fee_mode": "FeeTimeSchedulerLinear",
    "base_fee_mode_value": 0,
    "number_of_period": 0,
    "period_frequency": 0,
    "reduction_factor": 0,
    "collect_fee_mode": 2,
    "collect_fee_mode_name": "Compounding",
    "compounding_fee_bps": 10000,
    "dynamic_fee_input": null,
    "dynamic_fee_stored_fields_all_zero": true,
    "activation_type": "Timestamp",
    "activation_type_value": 1,
    "activation_point_input": null,
    "activation_point_stored": "current runtime timestamp",
    "has_alpha_vault": false,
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
    "pool_fee_padding_1": [
      0,
      0,
      0
    ],
    "token_a_program_flag_rule": "legacy SPL Token = 0; Token-2022 = 1; derived from validated base-token program",
    "token_b_program_flag": 0
  },
  "meteora_fixture": {
    "path": "tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so",
    "capture_slot": 435283743,
    "deployment_slot": 428936648,
    "program_data": "AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH",
    "upgrade_authority": "JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd",
    "size": 2174352,
    "sha256": "16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb"
  },
  "authorities": {
    "config": {
      "address": "522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a",
      "bump": 248,
      "seeds": [
        {"kind": "utf8", "value": "config"}
      ]
    },
    "protocol_authority": {
      "address": "6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN",
      "bump": 255,
      "seeds": [
        {"kind": "utf8", "value": "protocol_authority"},
        {"kind": "pubkey", "source": "authorities.config.address"}
      ]
    },
    "production_operational_authority": {
      "source": "deployment-time Alignment Controller authority PDA public key",
      "literal_public_key": null
    },
    "local_canary_operational_authority": {
      "public_key": "AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi",
      "scope": "local-only",
      "production_authority": false
    },
    "funding": {
      "minimum_reserve_lamports": 500000000,
      "prefunding_target_lamports": 3000000000,
      "initialization_rent_ceiling_lamports": 30000000,
      "required_floor_lamports": 530000000,
      "funding_margin_lamports": 2470000000
    }
  },
  "derivations": {
    "wrapper_program_data": {
      "program": "upgradeable_loader",
      "seeds": [
        {"kind": "pubkey", "source": "programs.wrapper"}
      ],
      "bump": 255,
      "address": "2CC1JVv9jJB6JetMWRqLLjLEpDuHdH5bc9D1K8SssGjs"
    },
    "launch": {
      "program": "wrapper",
      "seeds": [
        {"kind": "utf8", "value": "launch"},
        {"kind": "pubkey", "source": "base_mint"}
      ]
    },
    "position_nft_mint": {
      "program": "wrapper",
      "seeds": [
        {"kind": "utf8", "value": "meteora_position_nft"},
        {"kind": "pubkey", "source": "derivations.launch.address"}
      ]
    },
    "pool": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "cpool"},
        {"kind": "pubkey", "source": "lexicographically_greater(base_mint,wsol.mint)"},
        {"kind": "pubkey", "source": "lexicographically_lesser(base_mint,wsol.mint)"}
      ]
    },
    "position": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "position"},
        {"kind": "pubkey", "source": "derivations.position_nft_mint.address"}
      ]
    },
    "position_nft_account": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "position_nft_account"},
        {"kind": "pubkey", "source": "derivations.position_nft_mint.address"}
      ]
    },
    "base_vault": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "token_vault"},
        {"kind": "pubkey", "source": "base_mint"},
        {"kind": "pubkey", "source": "derivations.pool.address"}
      ]
    },
    "wsol_vault": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "token_vault"},
        {"kind": "pubkey", "source": "wsol.mint"},
        {"kind": "pubkey", "source": "derivations.pool.address"}
      ]
    },
    "base_badge": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "token_badge"},
        {"kind": "pubkey", "source": "base_mint"}
      ]
    },
    "wsol_badge": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "token_badge"},
        {"kind": "pubkey", "source": "wsol.mint"}
      ],
      "bump": 255,
      "address": "8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP"
    },
    "pool_authority": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "pool_authority"}
      ],
      "bump": 254,
      "address": "HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC"
    },
    "event_authority": {
      "program": "meteora",
      "seeds": [
        {"kind": "utf8", "value": "__event_authority"}
      ],
      "bump": 255,
      "address": "3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet"
    },
    "base_source_ata": {
      "program": "associated_token",
      "seeds": [
        {"kind": "pubkey", "source": "authorities.protocol_authority.address"},
        {"kind": "pubkey", "source": "base_token_program"},
        {"kind": "pubkey", "source": "base_mint"}
      ]
    },
    "wsol_source_ata": {
      "program": "associated_token",
      "seeds": [
        {"kind": "pubkey", "source": "authorities.protocol_authority.address"},
        {"kind": "pubkey", "source": "programs.legacy_token"},
        {"kind": "pubkey", "source": "wsol.mint"}
      ],
      "address": "5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK"
    }
  },
  "instructions": {
    "initialize_config": {
      "accounts": [
        {"name": "config", "signer": false, "writable": true},
        {"name": "protocol_authority", "signer": false, "writable": false},
        {"name": "bootstrap_authority", "signer": true, "writable": true},
        {"name": "wrapper_program", "signer": false, "writable": false},
        {"name": "wrapper_program_data", "signer": false, "writable": false},
        {"name": "system_program", "signer": false, "writable": false}
      ],
      "args": [
        {"name": "min_authority_reserve_lamports", "type": "u64", "value": "500000000"},
        {"name": "operational_authority", "type": "pubkey", "value": "deployment-time Alignment Controller authority PDA public key"}
      ]
    },
    "initialize_launch": {
      "accounts": [
        {"name": "config", "signer": false, "writable": false},
        {"name": "operational_authority", "signer": true, "writable": true},
        {"name": "base_mint", "signer": false, "writable": false},
        {"name": "quote_mint", "signer": false, "writable": false},
        {"name": "base_token_program", "signer": false, "writable": false},
        {"name": "quote_token_program", "signer": false, "writable": false},
        {"name": "base_badge", "signer": false, "writable": false},
        {"name": "launch", "signer": false, "writable": true},
        {"name": "system_program", "signer": false, "writable": false}
      ],
      "args": []
    },
    "initialize_meteora_compounding_pool": {
      "accounts": [
        {"name": "config", "signer": false, "writable": false},
        {"name": "operational_authority", "signer": true, "writable": false},
        {"name": "launch", "signer": false, "writable": true},
        {"name": "base_mint", "signer": false, "writable": false},
        {"name": "quote_mint", "signer": false, "writable": false},
        {"name": "base_source", "signer": false, "writable": true},
        {"name": "quote_source", "signer": false, "writable": true},
        {"name": "base_token_program", "signer": false, "writable": false},
        {"name": "quote_token_program", "signer": false, "writable": false},
        {"name": "protocol_authority", "signer": false, "writable": true},
        {"name": "meteora_program", "signer": false, "writable": false},
        {"name": "meteora_pool_authority", "signer": false, "writable": false},
        {"name": "meteora_pool", "signer": false, "writable": true},
        {"name": "position_nft_mint", "signer": false, "writable": true},
        {"name": "position_nft_account", "signer": false, "writable": true},
        {"name": "meteora_position", "signer": false, "writable": true},
        {"name": "base_vault", "signer": false, "writable": true},
        {"name": "quote_vault", "signer": false, "writable": true},
        {"name": "base_badge", "signer": false, "writable": false},
        {"name": "quote_badge", "signer": false, "writable": false},
        {"name": "meteora_event_authority", "signer": false, "writable": false},
        {"name": "token_2022_program", "signer": false, "writable": false},
        {"name": "system_program", "signer": false, "writable": false}
      ],
      "args": [
        {"name": "init_sqrt_price", "type": "u128", "value": "18446744073709551616"},
        {"name": "initial_liquidity", "type": "u128", "value": "18446744073709551616000000"},
        {"name": "max_base_debit", "type": "u64", "value": "2000000"},
        {"name": "max_quote_debit", "type": "u64", "value": "2000000"},
        {"name": "max_rent_debit_lamports", "type": "u64", "value": "30000000"}
      ]
    },
    "add_and_lock_meteora_liquidity": {
      "accounts": [
        {"name": "config", "signer": false, "writable": false},
        {"name": "operational_authority", "signer": true, "writable": false},
        {"name": "launch", "signer": false, "writable": true},
        {"name": "base_mint", "signer": false, "writable": false},
        {"name": "quote_mint", "signer": false, "writable": false},
        {"name": "base_source", "signer": false, "writable": true},
        {"name": "quote_source", "signer": false, "writable": true},
        {"name": "base_token_program", "signer": false, "writable": false},
        {"name": "quote_token_program", "signer": false, "writable": false},
        {"name": "protocol_authority", "signer": false, "writable": false},
        {"name": "meteora_program", "signer": false, "writable": false},
        {"name": "meteora_pool", "signer": false, "writable": true},
        {"name": "meteora_position", "signer": false, "writable": true},
        {"name": "position_nft_mint", "signer": false, "writable": false},
        {"name": "position_nft_account", "signer": false, "writable": true},
        {"name": "base_vault", "signer": false, "writable": true},
        {"name": "quote_vault", "signer": false, "writable": true},
        {"name": "base_badge", "signer": false, "writable": false},
        {"name": "quote_badge", "signer": false, "writable": false},
        {"name": "meteora_event_authority", "signer": false, "writable": false}
      ],
      "args": [
        {"name": "liquidity_delta", "type": "u128", "value": "184467440737095516160000"},
        {"name": "max_base_debit", "type": "u64", "value": "50000"},
        {"name": "max_quote_debit", "type": "u64", "value": "50000"}
      ]
    }
  },
  "events": {
    "MeteoraPoolInitialized": {
      "discriminator": [136, 17, 87, 85, 189, 169, 54, 20],
      "fields": [
        "launch",
        "pool",
        "position",
        "position_nft_mint",
        "actual_base_debit",
        "actual_quote_debit",
        "actual_rent_debit_lamports",
        "permanently_locked_liquidity"
      ]
    },
    "MeteoraLiquidityAddedAndLocked": {
      "discriminator": [158, 47, 250, 135, 122, 240, 154, 32],
      "fields": [
        "launch",
        "pool",
        "position",
        "actual_base_debit",
        "actual_quote_debit",
        "permanently_locked_liquidity_delta"
      ]
    }
  },
  "expected_success": {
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
    "source_debits_are_measured": true,
    "launch_cumulative_wsol_excludes_vault_surplus": true,
    "vault_surplus_preserved": true
  },
  "diagnostics": {
    "error_count": 83,
    "first_code": 6000,
    "last_code": 6082,
    "primary": [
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
      {"code": 6082, "name": "VaultSurplusChanged"}
    ]
  },
  "resource_envelope": {
    "compute_budget_recommendation": 1400000,
    "transaction_size_ceiling": 1232,
    "minimum_compute_headroom_bps": 7722,
    "minimum_size_headroom_bps": 1314,
    "scenarios": [
      {"name": "secure_config_bootstrap", "compute": 23859, "size": 391, "accounts": 7, "signers": 1, "writable": 2, "instructions": 2},
      {"name": "permissionless_token2022_initialization", "compute": 312790, "size": 1053, "accounts": 24, "signers": 1, "writable": 11, "instructions": 7},
      {"name": "prefunded_initialization", "compute": 318889, "size": 1070, "accounts": 24, "signers": 1, "writable": 11, "instructions": 8},
      {"name": "normal_add_and_lock", "compute": 172921, "size": 845, "accounts": 21, "signers": 1, "writable": 9, "instructions": 2},
      {"name": "surplus_add_and_lock", "compute": 172921, "size": 845, "accounts": 21, "signers": 1, "writable": 9, "instructions": 2},
      {"name": "badge_required_initialization", "compute": 273805, "size": 968, "accounts": 24, "signers": 1, "writable": 11, "instructions": 2},
      {"name": "post_swap_add_and_lock", "compute": 210428, "size": 845, "accounts": 21, "signers": 1, "writable": 9, "instructions": 2}
    ]
  },
  "local_canary": {
    "network": "local Agave only",
    "public_cluster_config_initialized": false,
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
    "initialization_signature": "NUGADrTNKiWQ1p6kwbsDuDzBQK6YaqqAN81SjE4rLENztKU5tSnTp4DodHu6Cu6hQedNu6ZqnZVZfN2qSn2XmWb",
    "initialization_slot": 20,
    "add_signature": "65AJijtVUMKmsDDAg7s6n1pvvYqHoQvquXS4CrXJf8K3hdvPrBrcieeZxxbCFi51fFKyaGdsPS4GsAsuCKRhcLZY",
    "add_slot": 21,
    "measured_rent_debit_lamports": 22606080,
    "authority_after_lamports": 2977393920,
    "initialization_base_debit": 1000000,
    "initialization_wsol_debit": 1000000,
    "add_base_debit": 10000,
    "add_wsol_debit": 10000,
    "final_locked_liquidity": "18629366840039276176998400",
    "primary_log_sha256": "bab9b1e5de9cd365f0a43c98df90240cd54c38e76785b9d2ff10045bb16c3d17",
    "validator_log_sha256": "47c6edfec07123f786c3ee537a0f0bb9688da8a4a6f9b1c93ac4cc25226b3603",
    "test_log_sha256": "a0ab379e7421f7bc63d38b52f62a041dd81867e9f78b2fa1f0173481aa0b8332",
    "status_sha256": "9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa"
  }
}
```
<!-- PHASE10_RELEASE_MANIFEST_END -->

## Secure bootstrap and local canary sequence

The authority reserve, prefunding target, and rent ceiling are the approved
Phase 10 release values. The price, liquidity, and token-debit maxima below
are local-canary inputs only. A production deployment must select its actual
market price, liquidity, later-liquidity delta, and token-debit maxima at
deployment time within wrapper validation and operator-approved bounds.

1. Build and verify the containing commit with
   `scripts/verify-meteora-wsol.sh`.
2. Load the verified wrapper ELF at the manifest wrapper program ID on the
   isolated local validator.
3. Derive and verify the wrapper ProgramData account and current deployment
   authority.
4. Fund the protocol-authority PDA to at least `3,000,000,000` lamports.
   Before initialization it must hold at least the
   `530,000,000`-lamport ceiling-plus-reserve floor.
5. Call `initialize_config` once with the current deployment authority as
   `bootstrap_authority`, `500,000,000` as the minimum reserve, and the
   local-canary public key
   `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi` as
   `operational_authority`. A production deployment substitutes its
   deployment-time Alignment Controller authority PDA public key for this
   local-only value.
6. Create the canonical protocol-authority base and WSOL source ATAs and fund
   them with the local canary amounts.
7. Call `initialize_launch` for the disposable base and canonical WSOL.
8. Derive every account exactly as listed in the manifest and call
   `initialize_meteora_compounding_pool` with the listed bounds.
9. Decode `MeteoraPoolInitialized` and verify the measured source and rent
   debits, the canonical pool and position, and zero unlocked and vested
   liquidity.
10. Call `add_and_lock_meteora_liquidity` once with the listed bounded delta
    and maxima.
11. Decode `MeteoraLiquidityAddedAndLocked` and verify the measured debits,
    cumulative Launch accounting, unchanged vault surplus, and the exact final
    locked state.

## Local canary result

The primary local canary ran only on local Agave with the final wrapper ELF and
the pinned deployed Meteora fixture. It initialized one disposable
base/WSOL pool and executed one later add-and-lock. The measured initialization
rent debit was `22,606,080` lamports, which is below the `30,000,000` ceiling.
The remaining authority balance was `2,977,393,920` lamports, which is above
the `500,000,000` reserve. Immediate initialization state and final
post-add state matched the manifest.

No public-cluster Config was initialized. The local canary public key must not
be used as or documented as the production operational authority.

## Publication state

This package is local. Pushing the Phase 10 candidate, opening a pull request,
merging, tagging, changing the default branch, and running hosted verification
on the new candidate require separate explicit authorization.
