use anchor_lang::prelude::*;

use crate::core::{
    constants::{LEGACY_TOKEN_PROGRAM, WSOL_MINT},
    errors::AlignmentError,
};

pub const BASE_TRADING_FEE_BPS: u64 = 25;
pub const BASE_FEE_NUMERATOR: u64 = 2_500_000;
pub const COMPOUNDING_FEE_BPS: u16 = 10_000;
pub const COLLECT_FEE_MODE_COMPOUNDING: u8 = 2;
pub const ACTIVATION_TYPE_TIMESTAMP: u8 = 1;
pub const CUSTOMIZABLE_POOL_TYPE: u8 = 1;
pub const CURRENT_POOL_FEE_VERSION: u8 = 1;
pub const PROTOCOL_FEE_PERCENT: u8 = 20;
pub const REFERRAL_FEE_PERCENT: u8 = 20;
pub const LAYOUT_VERSION_V1: u8 = 1;
pub const POOL_STATUS_ENABLED: u8 = 0;
pub const TOKEN_PROGRAM_LEGACY_FLAG: u8 = 0;
pub const TOKEN_PROGRAM_2022_FLAG: u8 = 1;
pub const DEAD_LIQUIDITY: u128 = cp_amm::DEAD_LIQUIDITY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenPoolExpectations {
    pub creator: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    /// Timestamp immediately before the initialization CPI.
    pub activation_point_floor: u64,
    /// Timestamp immediately after the initialization CPI.
    pub activation_point_ceiling: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultBalance {
    pub tracked_amount: u64,
    pub physical_amount: u64,
    pub surplus: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultSurpluses {
    pub base: u64,
    pub quote: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompoundingVaultSnapshot {
    pub base: VaultBalance,
    pub quote: VaultBalance,
}

impl CompoundingVaultSnapshot {
    pub fn surpluses(self) -> VaultSurpluses {
        VaultSurpluses {
            base: self.base.surplus,
            quote: self.quote.surplus,
        }
    }
}

pub fn fixed_base_fee_borsh_bytes() -> [u8; 27] {
    let mut data = [0u8; 27];
    data[..8].copy_from_slice(&BASE_FEE_NUMERATOR.to_le_bytes());
    // number_of_period, period_frequency, reduction_factor and the linear
    // BaseFeeMode discriminant are all zero.
    data
}

pub fn fixed_base_fee_aligned_bytes() -> [u8; 32] {
    let mut data = [0u8; 32];
    data[..8].copy_from_slice(&BASE_FEE_NUMERATOR.to_le_bytes());
    // The pinned PodAlignedFeeTimeScheduler places base_fee_mode at byte 8.
    // Every other scheduler field is zero for this static linear fee.
    data
}

pub fn fixed_pool_fee_parameters() -> cp_amm::params::fee_parameters::PoolFeeParameters {
    cp_amm::params::fee_parameters::PoolFeeParameters {
        base_fee: cp_amm::params::fee_parameters::BaseFeeParameters {
            data: fixed_base_fee_borsh_bytes(),
        },
        compounding_fee_bps: COMPOUNDING_FEE_BPS,
        padding: 0,
        dynamic_fee: None,
    }
}

pub fn fixed_initialize_parameters(
    init_sqrt_price: u128,
    liquidity: u128,
) -> cp_amm::InitializeCustomizablePoolParameters {
    cp_amm::InitializeCustomizablePoolParameters {
        pool_fees: fixed_pool_fee_parameters(),
        sqrt_min_price: 0,
        sqrt_max_price: u128::MAX,
        has_alpha_vault: false,
        liquidity,
        sqrt_price: init_sqrt_price,
        activation_type: ACTIVATION_TYPE_TIMESTAMP,
        collect_fee_mode: COLLECT_FEE_MODE_COMPOUNDING,
        activation_point: None,
    }
}

pub fn validate_initial_liquidity(liquidity: u128) -> Result<()> {
    require!(liquidity > 0, AlignmentError::InvalidLiquidityAmount);
    require!(
        liquidity > DEAD_LIQUIDITY,
        AlignmentError::LiquidityDoesNotExceedDeadLiquidity
    );
    Ok(())
}

pub fn validate_liquidity_delta(liquidity: u128) -> Result<()> {
    require!(liquidity > 0, AlignmentError::InvalidLiquidityAmount);
    Ok(())
}

fn expected_token_program_flag(token_program: &Pubkey) -> Result<u8> {
    if *token_program == anchor_spl::token::ID {
        Ok(TOKEN_PROGRAM_LEGACY_FLAG)
    } else if *token_program == anchor_spl::token_2022::ID {
        Ok(TOKEN_PROGRAM_2022_FLAG)
    } else {
        err!(AlignmentError::InvalidTokenProgram)
    }
}

fn dynamic_fee_is_disabled(dynamic_fee: &cp_amm::state::fee::DynamicFeeStruct) -> bool {
    dynamic_fee.initialized == 0
        && dynamic_fee.max_volatility_accumulator == 0
        && dynamic_fee.variable_fee_control == 0
        && dynamic_fee.bin_step == 0
        && dynamic_fee.filter_period == 0
        && dynamic_fee.decay_period == 0
        && dynamic_fee.reduction_factor == 0
        && dynamic_fee.last_update_timestamp == 0
        && dynamic_fee.bin_step_u128 == 0
        && dynamic_fee.sqrt_price_reference == 0
        && dynamic_fee.volatility_accumulator == 0
        && dynamic_fee.volatility_reference == 0
}

/// Revalidates the entire immutable pool identity and frozen fee/activation
/// configuration. It intentionally does not compare mutable reserves, price,
/// or liquidity amounts.
pub fn validate_frozen_pool(
    pool: &cp_amm::state::Pool,
    expected: FrozenPoolExpectations,
) -> Result<()> {
    require_keys_neq!(
        expected.base_mint,
        WSOL_MINT,
        AlignmentError::BaseMintIsWsol
    );
    require_keys_eq!(
        expected.quote_mint,
        WSOL_MINT,
        AlignmentError::InvalidWsolMint
    );
    require_keys_eq!(
        expected.quote_token_program,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolTokenProgram
    );
    require!(
        pool.token_a_mint == expected.base_mint && pool.token_b_mint == WSOL_MINT,
        AlignmentError::InvalidTokenOrientation
    );
    require!(
        pool.token_a_vault == expected.base_vault && pool.creator == expected.creator,
        AlignmentError::InvalidMeteoraPoolState
    );
    require_keys_eq!(
        pool.token_b_vault,
        expected.quote_vault,
        AlignmentError::InvalidWsolVault
    );
    require!(
        pool.token_a_flag == expected_token_program_flag(&expected.base_token_program)?,
        AlignmentError::InvalidMeteoraPoolState
    );
    require_eq!(
        pool.token_b_flag,
        TOKEN_PROGRAM_LEGACY_FLAG,
        AlignmentError::InvalidTokenOrientation
    );
    require!(
        pool.collect_fee_mode == COLLECT_FEE_MODE_COMPOUNDING
            && pool.pool_type == CUSTOMIZABLE_POOL_TYPE
            && pool.pool_status == POOL_STATUS_ENABLED
            && pool.fee_version == CURRENT_POOL_FEE_VERSION
            && pool.layout_version == LAYOUT_VERSION_V1,
        AlignmentError::InvalidMeteoraPoolState
    );
    require!(
        pool.sqrt_min_price == 0
            && pool.sqrt_max_price == u128::MAX
            && pool.sqrt_price >= cp_amm::constants::MIN_SQRT_PRICE
            && pool.sqrt_price <= cp_amm::constants::MAX_SQRT_PRICE,
        AlignmentError::InvalidMeteoraPoolState
    );
    require_keys_eq!(
        pool.whitelisted_vault,
        Pubkey::default(),
        AlignmentError::InvalidPoolAlphaVaultConfiguration
    );
    require!(
        pool.activation_type == ACTIVATION_TYPE_TIMESTAMP
            && pool.activation_point >= expected.activation_point_floor
            && pool.activation_point <= expected.activation_point_ceiling,
        AlignmentError::InvalidPoolActivationConfiguration
    );

    let fees = &pool.pool_fees;
    require!(
        fees.base_fee.base_fee_info.data == fixed_base_fee_aligned_bytes()
            && fees.base_fee.padding_1 == 0
            && fees.protocol_fee_percent == PROTOCOL_FEE_PERCENT
            && fees.padding_0 == 0
            && fees.referral_fee_percent == REFERRAL_FEE_PERCENT
            && fees.padding_1.iter().all(|byte| *byte == 0)
            && fees.compounding_fee_bps == COMPOUNDING_FEE_BPS
            && dynamic_fee_is_disabled(&fees.dynamic_fee)
            && fees.init_sqrt_price >= cp_amm::constants::MIN_SQRT_PRICE
            && fees.init_sqrt_price <= cp_amm::constants::MAX_SQRT_PRICE,
        AlignmentError::InvalidPoolFeeConfiguration
    );
    Ok(())
}

pub fn calculate_vault_balance(
    reserve: u64,
    protocol_fee: u64,
    physical_amount: u64,
) -> Result<VaultBalance> {
    let tracked_amount = reserve
        .checked_add(protocol_fee)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    let surplus = physical_amount
        .checked_sub(tracked_amount)
        .ok_or_else(|| error!(AlignmentError::VaultDeficit))?;
    Ok(VaultBalance {
        tracked_amount,
        physical_amount,
        surplus,
    })
}

/// Captures physical balances, tracked liabilities, and token surplus for both
/// Compounding vaults at one operation boundary.
pub fn capture_compounding_vault_snapshot(
    pool: &cp_amm::state::Pool,
    base_vault_amount: u64,
    quote_vault_amount: u64,
) -> Result<CompoundingVaultSnapshot> {
    let base =
        calculate_vault_balance(pool.token_a_amount, pool.protocol_a_fee, base_vault_amount)?;
    let quote =
        calculate_vault_balance(pool.token_b_amount, pool.protocol_b_fee, quote_vault_amount)?;
    Ok(CompoundingVaultSnapshot { base, quote })
}

/// Returns only the surplus fields when callers do not need the complete
/// operation-boundary accounting snapshot.
pub fn capture_compounding_vault_surpluses(
    pool: &cp_amm::state::Pool,
    base_vault_amount: u64,
    quote_vault_amount: u64,
) -> Result<VaultSurpluses> {
    Ok(
        capture_compounding_vault_snapshot(pool, base_vault_amount, quote_vault_amount)?
            .surpluses(),
    )
}

pub fn expected_initial_wsol_surplus(prefund_lamports: u64, native_rent_reserve: u64) -> u64 {
    prefund_lamports.saturating_sub(native_rent_reserve)
}

fn calculate_initial_wsol_vault_balance(
    reserve: u64,
    protocol_fee: u64,
    physical_amount: u64,
) -> Result<VaultBalance> {
    let tracked_amount = reserve
        .checked_sub(protocol_fee)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    let surplus = physical_amount
        .checked_sub(tracked_amount)
        .ok_or_else(|| error!(AlignmentError::VaultDeficit))?;
    Ok(VaultBalance {
        tracked_amount,
        physical_amount,
        surplus,
    })
}

pub fn validate_initial_compounding_vault_balances(
    pool: &cp_amm::state::Pool,
    base_vault_amount: u64,
    quote_vault_amount: u64,
    expected_wsol_surplus: u64,
) -> Result<()> {
    let base =
        calculate_vault_balance(pool.token_a_amount, pool.protocol_a_fee, base_vault_amount)?;
    let quote = calculate_initial_wsol_vault_balance(
        pool.token_b_amount,
        pool.protocol_b_fee,
        quote_vault_amount,
    )?;
    require!(
        base.surplus == 0 && quote.surplus == expected_wsol_surplus,
        AlignmentError::MeteoraPostconditionFailed
    );
    Ok(())
}

pub fn validate_preserved_vault_surplus(
    before: VaultSurpluses,
    after: VaultSurpluses,
) -> Result<()> {
    require!(after == before, AlignmentError::VaultSurplusChanged);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::Error;

    fn assert_anchor_error(result: Result<()>, expected_name: &str) {
        match result.expect_err("validation must fail") {
            Error::AnchorError(error) => assert_eq!(error.error_name, expected_name),
            error => panic!("expected Anchor error {expected_name}, received {error:?}"),
        }
    }

    #[test]
    fn fixed_fee_is_exactly_twenty_five_basis_points() {
        let expected = BASE_TRADING_FEE_BPS * cp_amm::constants::fee::FEE_DENOMINATOR
            / u64::from(cp_amm::constants::fee::MAX_BASIS_POINT);
        assert_eq!(BASE_FEE_NUMERATOR, expected);
        assert_eq!(
            &fixed_base_fee_borsh_bytes()[..8],
            &BASE_FEE_NUMERATOR.to_le_bytes()
        );
        assert!(fixed_base_fee_borsh_bytes()[8..]
            .iter()
            .all(|byte| *byte == 0));
    }

    #[test]
    fn initializer_is_frozen_to_compounding_timestamp_mode() {
        let params =
            fixed_initialize_parameters(cp_amm::constants::MIN_SQRT_PRICE, DEAD_LIQUIDITY + 1);
        assert_eq!(params.collect_fee_mode, COLLECT_FEE_MODE_COMPOUNDING);
        assert_eq!(params.activation_type, ACTIVATION_TYPE_TIMESTAMP);
        assert_eq!(params.activation_point, None);
        assert!(!params.has_alpha_vault);
        assert!(params.pool_fees.dynamic_fee.is_none());
        assert_eq!(params.pool_fees.compounding_fee_bps, COMPOUNDING_FEE_BPS);
    }

    #[test]
    fn liquidity_boundaries_require_positive_lockable_amounts() {
        let initial_cases = [
            (0, Some("InvalidLiquidityAmount")),
            (DEAD_LIQUIDITY, Some("LiquidityDoesNotExceedDeadLiquidity")),
            (DEAD_LIQUIDITY + 1, None),
        ];
        for (liquidity, expected_error) in initial_cases {
            let result = validate_initial_liquidity(liquidity);
            if let Some(expected_error) = expected_error {
                assert_anchor_error(result, expected_error);
            } else {
                assert!(result.is_ok(), "initial liquidity {liquidity} must pass");
            }
        }

        let later_cases = [(0, Some("InvalidLiquidityAmount")), (1, None)];
        for (liquidity, expected_error) in later_cases {
            let result = validate_liquidity_delta(liquidity);
            if let Some(expected_error) = expected_error {
                assert_anchor_error(result, expected_error);
            } else {
                assert!(result.is_ok(), "later liquidity {liquidity} must pass");
            }
        }
    }

    #[test]
    fn reversed_base_wsol_pool_orientation_is_rejected() {
        let base_mint = Pubkey::new_unique();
        let pool = cp_amm::state::Pool {
            token_a_mint: WSOL_MINT,
            token_b_mint: base_mint,
            ..Default::default()
        };
        let expected = FrozenPoolExpectations {
            creator: Pubkey::new_unique(),
            base_mint,
            quote_mint: WSOL_MINT,
            base_vault: Pubkey::new_unique(),
            quote_vault: Pubkey::new_unique(),
            base_token_program: anchor_spl::token::ID,
            quote_token_program: LEGACY_TOKEN_PROGRAM,
            activation_point_floor: 0,
            activation_point_ceiling: u64::MAX,
        };

        assert_anchor_error(
            validate_frozen_pool(&pool, expected),
            "InvalidTokenOrientation",
        );
    }

    #[test]
    fn vault_liability_includes_protocol_fees_and_accepts_positive_surplus() {
        let pool = cp_amm::state::Pool {
            token_a_amount: 100,
            token_b_amount: 200,
            protocol_a_fee: 3,
            protocol_b_fee: 4,
            ..Default::default()
        };
        assert!(capture_compounding_vault_snapshot(&pool, 103, 204).is_ok());
        assert!(capture_compounding_vault_snapshot(&pool, 100, 200).is_err());
        assert_eq!(
            capture_compounding_vault_surpluses(&pool, 108, 213).unwrap(),
            VaultSurpluses { base: 5, quote: 9 }
        );
        assert_eq!(
            capture_compounding_vault_snapshot(&pool, 108, 213).unwrap(),
            CompoundingVaultSnapshot {
                base: VaultBalance {
                    tracked_amount: 103,
                    physical_amount: 108,
                    surplus: 5,
                },
                quote: VaultBalance {
                    tracked_amount: 204,
                    physical_amount: 213,
                    surplus: 9,
                },
            }
        );
    }

    #[test]
    fn vault_liability_rejects_deficit_and_checked_overflow() {
        assert_anchor_error(
            calculate_vault_balance(10, 2, 11).map(|_| ()),
            "VaultDeficit",
        );
        assert_anchor_error(
            calculate_vault_balance(u64::MAX, 1, u64::MAX).map(|_| ()),
            "ArithmeticOverflow",
        );
    }

    #[test]
    fn initial_wsol_surplus_boundaries_equal_prefund_above_runtime_reserve() {
        let native_rent_reserve = 2_039_280;
        let cases = [
            (0, 0),
            (1, 0),
            (native_rent_reserve, 0),
            (native_rent_reserve + 1, 1),
            (native_rent_reserve + 777_777, 777_777),
        ];

        for (prefund_lamports, expected_surplus) in cases {
            assert_eq!(
                expected_initial_wsol_surplus(prefund_lamports, native_rent_reserve),
                expected_surplus,
                "prefund_lamports={prefund_lamports}"
            );
        }
    }

    #[test]
    fn initial_vault_accounting_uses_checked_expected_wsol_surplus() {
        let pool = cp_amm::state::Pool {
            token_a_amount: 100,
            token_b_amount: 200,
            protocol_a_fee: 3,
            protocol_b_fee: 4,
            ..Default::default()
        };

        assert_eq!(
            calculate_initial_wsol_vault_balance(200, 4, 205).unwrap(),
            VaultBalance {
                tracked_amount: 196,
                physical_amount: 205,
                surplus: 9,
            }
        );
        assert!(validate_initial_compounding_vault_balances(&pool, 103, 205, 9).is_ok());
        assert_anchor_error(
            validate_initial_compounding_vault_balances(&pool, 104, 205, 9),
            "MeteoraPostconditionFailed",
        );
        assert_anchor_error(
            validate_initial_compounding_vault_balances(&pool, 103, 205, 8),
            "MeteoraPostconditionFailed",
        );
        assert_anchor_error(
            calculate_initial_wsol_vault_balance(3, 4, 0).map(|_| ()),
            "ArithmeticOverflow",
        );
        assert_anchor_error(
            calculate_initial_wsol_vault_balance(10, 0, 9).map(|_| ()),
            "VaultDeficit",
        );
    }

    #[test]
    fn vault_surplus_must_be_preserved_exactly() {
        let before = VaultSurpluses { base: 5, quote: 9 };
        assert!(validate_preserved_vault_surplus(before, before).is_ok());
        assert_anchor_error(
            validate_preserved_vault_surplus(before, VaultSurpluses { base: 6, quote: 9 }),
            "VaultSurplusChanged",
        );
    }
}
