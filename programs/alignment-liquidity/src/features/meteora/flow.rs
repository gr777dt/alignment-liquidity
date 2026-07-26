use anchor_lang::{prelude::*, solana_program::program_pack::Pack};

use crate::{
    core::{
        constants::{LEGACY_TOKEN_PROGRAM, WSOL_MINT},
        errors::AlignmentError,
        mint::validate_stored_mint_profile,
        seeds::{POSITION_NFT_MINT_SEED, PROTOCOL_AUTHORITY_SEED},
        wsol::{validate_base_mint_not_wsol, validate_canonical_wsol_mint},
    },
    features::launch::{Launch, LaunchStatus},
};

use super::{
    accounts::{AddAndLockMeteoraLiquidity, InitializeMeteoraCompoundingPool},
    cpi,
    events::{MeteoraLiquidityAddedAndLocked, MeteoraPoolInitialized},
    fee::{self, FrozenPoolExpectations},
    pda, snapshot, validation,
};

fn current_timestamp() -> Result<u64> {
    u64::try_from(Clock::get()?.unix_timestamp)
        .map_err(|_| error!(AlignmentError::InvalidPoolActivationConfiguration))
}

fn native_wsol_rent_reserve() -> Result<u64> {
    Ok(Rent::get()?.minimum_balance(anchor_spl::token::spl_token::state::Account::LEN))
}

fn pool_loader<'info>(
    account: &'info AccountInfo<'info>,
) -> Result<AccountLoader<'info, cp_amm::state::Pool>> {
    AccountLoader::<cp_amm::state::Pool>::try_from(account)
        .map_err(|_| error!(AlignmentError::AccountReloadFailed))
}

fn position_loader<'info>(
    account: &'info AccountInfo<'info>,
) -> Result<AccountLoader<'info, cp_amm::state::Position>> {
    AccountLoader::<cp_amm::state::Position>::try_from(account)
        .map_err(|_| error!(AlignmentError::AccountReloadFailed))
}

fn validate_registered_mint_boundary(
    launch: &Launch,
    base_mint: &AccountInfo<'_>,
    quote_mint: &AccountInfo<'_>,
    base_token_program: &Pubkey,
    quote_token_program: &Pubkey,
    base_badge: &AccountInfo<'_>,
    quote_badge: &AccountInfo<'_>,
) -> Result<()> {
    launch.validate_registered_identity()?;
    validate_base_mint_not_wsol(base_mint.key)?;
    require_keys_eq!(
        base_mint.key(),
        launch.base_mint,
        AlignmentError::InvalidLaunch
    );
    require_keys_eq!(quote_mint.key(), WSOL_MINT, AlignmentError::InvalidWsolMint);
    require_keys_eq!(
        *base_token_program,
        launch.base_token_program,
        AlignmentError::InvalidBaseTokenProgram
    );
    require_keys_eq!(
        *quote_token_program,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolTokenProgram
    );

    validation::revalidate_mint_and_badge(
        base_mint,
        base_token_program,
        base_badge,
        launch.base_decimals,
        launch.base_mint_profile,
    )?;
    pda::validate_wsol_badge_sentinel(quote_badge.key)?;
    let wsol_inspection = validate_canonical_wsol_mint(quote_mint, quote_token_program)?;
    validate_stored_mint_profile(
        wsol_inspection,
        launch.quote_decimals,
        launch.quote_mint_profile,
    )?;
    Ok(())
}

fn expected_initial_source_debits(
    base_mint: &AccountInfo<'_>,
    quote_mint: &AccountInfo<'_>,
    init_sqrt_price: u128,
    initial_liquidity: u128,
) -> Result<(u64, u64, u128, u128)> {
    let information = cp_amm::get_initial_pool_information(
        cp_amm::state::CollectFeeMode::Compounding,
        0,
        u128::MAX,
        init_sqrt_price,
        initial_liquidity,
    )?;
    let base_amount = {
        let data = base_mint
            .try_borrow_data()
            .map_err(|_| error!(AlignmentError::InvalidMintData))?;
        cp_amm::token::calculate_transfer_fee_included_amount(&data, information.token_a_amount)?
            .amount
            .max(1)
    };
    let quote_amount = {
        let data = quote_mint
            .try_borrow_data()
            .map_err(|_| error!(AlignmentError::InvalidMintData))?;
        cp_amm::token::calculate_transfer_fee_included_amount(&data, information.token_b_amount)?
            .amount
            .max(1)
    };
    Ok((
        base_amount,
        quote_amount,
        information.initial_liquidity,
        information.sqrt_price,
    ))
}

pub fn initialize_pool<'info>(
    ctx: Context<'info, InitializeMeteoraCompoundingPool<'info>>,
    init_sqrt_price: u128,
    initial_liquidity: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
    max_rent_debit_lamports: u64,
) -> Result<()> {
    ctx.accounts.config.validate_version()?;
    ctx.accounts.launch.validate_version()?;
    ctx.accounts.launch.require_uninitialized()?;
    require!(
        ctx.accounts.launch.status == LaunchStatus::Uninitialized
            && ctx.accounts.launch.meteora_pool == Pubkey::default()
            && ctx.accounts.launch.meteora_position == Pubkey::default()
            && ctx.accounts.launch.position_nft_mint == Pubkey::default()
            && ctx.accounts.launch.position_nft_account == Pubkey::default()
            && ctx.accounts.launch.cumulative_base_deposited == 0
            && ctx.accounts.launch.cumulative_quote_deposited == 0
            && ctx.accounts.launch.cumulative_liquidity_locked == 0
            && ctx.accounts.launch.base_mint_profile.is_validated()
            && ctx.accounts.launch.quote_mint_profile == crate::core::mint::MintProfile::legacy(),
        AlignmentError::LaunchNotUninitialized
    );
    ctx.accounts.launch.validate_registered_identity()?;
    require!(
        ctx.accounts.launch.config_bump == ctx.accounts.config.config_bump
            && ctx.accounts.launch.protocol_authority_bump
                == ctx.accounts.config.protocol_authority_bump,
        AlignmentError::InvalidLaunch
    );
    validate_base_mint_not_wsol(&ctx.accounts.base_mint.key())?;
    fee::validate_initial_liquidity(initial_liquidity)?;
    require!(
        (cp_amm::constants::MIN_SQRT_PRICE..=cp_amm::constants::MAX_SQRT_PRICE)
            .contains(&init_sqrt_price),
        AlignmentError::InvalidMeteoraPoolState
    );

    let config_key = ctx.accounts.config.key();
    let launch_key = ctx.accounts.launch.key();
    let protocol_authority_key = ctx.accounts.protocol_authority.key();
    let base_mint_key = ctx.accounts.base_mint.key();
    let quote_mint_key = ctx.accounts.quote_mint.key();
    let base_token_program_key = ctx.accounts.base_token_program.key();
    let quote_token_program_key = ctx.accounts.quote_token_program.key();
    let position_nft_mint_key = ctx.accounts.position_nft_mint.key();
    let pool_key = ctx.accounts.meteora_pool.key();
    let expected_native_reserve = native_wsol_rent_reserve()?;

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_meteora_program(&ctx.accounts.meteora_program)?;
    validation::validate_protocol_authority(
        &ctx.accounts.protocol_authority,
        &config_key,
        ctx.accounts.launch.protocol_authority_bump,
    )?;
    validation::validate_authority_funding(
        ctx.accounts.protocol_authority.lamports(),
        max_rent_debit_lamports,
        ctx.accounts.config.min_authority_reserve_lamports,
    )?;
    pda::validate_pool_authority_address(&ctx.accounts.meteora_pool_authority.key())?;
    pda::validate_event_authority_address(&ctx.accounts.meteora_event_authority.key())?;
    pda::validate_wrapper_position_nft_mint(
        &position_nft_mint_key,
        &launch_key,
        ctx.accounts.launch.position_nft_mint_bump,
    )?;
    validation::validate_uninitialized_pool_account(
        &ctx.accounts.meteora_pool,
        &base_mint_key,
        &quote_mint_key,
    )?;
    pda::validate_position_address(&ctx.accounts.meteora_position.key(), &position_nft_mint_key)?;
    pda::validate_position_nft_account_address(
        &ctx.accounts.position_nft_account.key(),
        &position_nft_mint_key,
    )?;
    pda::validate_token_vault_address(&ctx.accounts.base_vault.key(), &base_mint_key, &pool_key)?;
    pda::validate_wsol_vault_address(&ctx.accounts.quote_vault.key(), &pool_key)?;
    validation::validate_creation_account(
        &ctx.accounts.position_nft_mint,
        AlignmentError::InvalidPositionNftMint,
    )?;
    validation::validate_creation_account(
        &ctx.accounts.position_nft_account,
        AlignmentError::InvalidPositionNftAccount,
    )?;
    validation::validate_creation_account(
        &ctx.accounts.meteora_position,
        AlignmentError::InvalidMeteoraPosition,
    )?;
    validation::validate_creation_account(
        &ctx.accounts.base_vault,
        AlignmentError::InvalidMeteoraVault,
    )?;
    validation::validate_creation_account(
        &ctx.accounts.quote_vault,
        AlignmentError::InvalidWsolVault,
    )?;

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_before = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;

    let before = snapshot::capture_funding_snapshot(
        &ctx.accounts.protocol_authority,
        &ctx.accounts.base_source.to_account_info(),
        quote_source_before,
    )?;
    let (expected_base_debit, expected_quote_debit, expected_lockable, expected_stored_sqrt_price) =
        expected_initial_source_debits(
            &ctx.accounts.base_mint.to_account_info(),
            &ctx.accounts.quote_mint.to_account_info(),
            init_sqrt_price,
            initial_liquidity,
        )?;
    let dead_liquidity_adjusted = initial_liquidity
        .checked_sub(fee::DEAD_LIQUIDITY)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    require_eq!(
        expected_lockable,
        dead_liquidity_adjusted,
        AlignmentError::PermanentLockMismatch
    );
    require!(
        expected_base_debit <= max_base_debit,
        AlignmentError::BaseDebitExceeded
    );
    require!(
        expected_quote_debit <= max_quote_debit,
        AlignmentError::QuoteDebitExceeded
    );
    snapshot::require_available_source_balances(before, expected_base_debit, expected_quote_debit)?;

    let activation_floor = current_timestamp()?;
    let protocol_bump = [ctx.accounts.launch.protocol_authority_bump];
    let position_mint_bump = [ctx.accounts.launch.position_nft_mint_bump];
    let protocol_seeds: &[&[u8]] = &[PROTOCOL_AUTHORITY_SEED, config_key.as_ref(), &protocol_bump];
    let position_mint_seeds: &[&[u8]] = &[
        POSITION_NFT_MINT_SEED,
        launch_key.as_ref(),
        &position_mint_bump,
    ];
    let initializer_signers: &[&[&[u8]]] = &[protocol_seeds, position_mint_seeds];
    let quote_vault_prefund_lamports = ctx.accounts.quote_vault.lamports();
    let expected_initial_wsol_surplus =
        fee::expected_initial_wsol_surplus(quote_vault_prefund_lamports, expected_native_reserve);
    cpi::initialize_customizable_pool(
        ctx.accounts,
        fee::fixed_initialize_parameters(init_sqrt_price, initial_liquidity),
        initializer_signers,
    )?;

    validation::validate_initialized_pool_account(
        &ctx.accounts.meteora_pool,
        &base_mint_key,
        &quote_mint_key,
    )?;
    validation::validate_initialized_position_account(
        &ctx.accounts.meteora_position,
        &position_nft_mint_key,
    )?;
    let lockable_liquidity = {
        let loader = position_loader(ctx.accounts.meteora_position.as_ref())?;
        let position = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        validation::validate_position_state(&position, &pool_key, &position_nft_mint_key)?;
        require_eq!(
            position.unlocked_liquidity,
            expected_lockable,
            AlignmentError::PermanentLockMismatch
        );
        require_eq!(
            position.permanent_locked_liquidity,
            0,
            AlignmentError::PermanentLockMismatch
        );
        require_eq!(
            position.vested_liquidity,
            0,
            AlignmentError::PermanentLockMismatch
        );
        position.unlocked_liquidity
    };
    validation::validate_position_nft_mint(
        &ctx.accounts.position_nft_mint,
        &launch_key,
        ctx.accounts.launch.position_nft_mint_bump,
        &pool_key,
    )?;
    validation::validate_position_nft_account(
        &ctx.accounts.position_nft_account,
        &position_nft_mint_key,
        &protocol_authority_key,
    )?;
    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_before_lock = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_source_before_lock.unsynchronized_lamport_surplus,
        before.quote_source_unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let base_vault_before_lock = validation::validate_base_vault(
        &ctx.accounts.base_vault,
        &base_mint_key,
        &base_token_program_key,
        &pool_key,
    )?;
    let quote_vault_before_lock = validation::validate_wsol_vault(
        &ctx.accounts.quote_vault,
        &pool_key,
        expected_native_reserve,
    )?;
    {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        fee::validate_frozen_pool(
            &pool,
            FrozenPoolExpectations {
                creator: protocol_authority_key,
                base_mint: base_mint_key,
                quote_mint: WSOL_MINT,
                base_vault: ctx.accounts.base_vault.key(),
                quote_vault: ctx.accounts.quote_vault.key(),
                base_token_program: base_token_program_key,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                activation_point_floor: activation_floor,
                activation_point_ceiling: current_timestamp()?,
            },
        )?;
        fee::validate_initial_compounding_vault_balances(
            &pool,
            base_vault_before_lock,
            quote_vault_before_lock.synchronized_amount,
            expected_initial_wsol_surplus,
        )?;
    }
    validation::validate_meteora_program(&ctx.accounts.meteora_program)?;
    validation::validate_protocol_authority(
        &ctx.accounts.protocol_authority,
        &config_key,
        ctx.accounts.launch.protocol_authority_bump,
    )?;
    pda::validate_event_authority_address(&ctx.accounts.meteora_event_authority.key())?;
    let lock_signers: &[&[&[u8]]] = &[protocol_seeds];
    cpi::permanent_lock_initial(ctx.accounts, lockable_liquidity, lock_signers)?;

    let activation_ceiling = current_timestamp()?;
    let quote_source_after = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    let after = snapshot::capture_funding_snapshot(
        &ctx.accounts.protocol_authority,
        &ctx.accounts.base_source.to_account_info(),
        quote_source_after,
    )?;
    let actual_debits = snapshot::calculate_actual_debits(before, after)?;
    snapshot::enforce_initial_debit_limits(
        actual_debits,
        max_base_debit,
        max_quote_debit,
        max_rent_debit_lamports,
        after.authority_lamports,
        ctx.accounts.config.min_authority_reserve_lamports,
    )?;
    require_eq!(
        actual_debits.base_amount,
        expected_base_debit,
        AlignmentError::MeteoraPostconditionFailed
    );
    require_eq!(
        actual_debits.quote_amount,
        expected_quote_debit,
        AlignmentError::MeteoraPostconditionFailed
    );

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_final = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_source_final.unsynchronized_lamport_surplus,
        before.quote_source_unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let base_vault_amount = validation::validate_base_vault(
        &ctx.accounts.base_vault,
        &base_mint_key,
        &base_token_program_key,
        &pool_key,
    )?;
    let quote_vault_state = validation::validate_wsol_vault(
        &ctx.accounts.quote_vault,
        &pool_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_vault_state.unsynchronized_lamport_surplus,
        quote_vault_before_lock.unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );

    {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        fee::validate_frozen_pool(
            &pool,
            FrozenPoolExpectations {
                creator: protocol_authority_key,
                base_mint: base_mint_key,
                quote_mint: WSOL_MINT,
                base_vault: ctx.accounts.base_vault.key(),
                quote_vault: ctx.accounts.quote_vault.key(),
                base_token_program: base_token_program_key,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                activation_point_floor: activation_floor,
                activation_point_ceiling: activation_ceiling,
            },
        )?;
        fee::validate_initial_compounding_vault_balances(
            &pool,
            base_vault_amount,
            quote_vault_state.synchronized_amount,
            expected_initial_wsol_surplus,
        )?;
        require!(
            pool.sqrt_price == expected_stored_sqrt_price
                && pool.liquidity == initial_liquidity
                && pool.permanent_lock_liquidity == lockable_liquidity
                && pool.metrics.total_position == 1,
            AlignmentError::MeteoraPostconditionFailed
        );
    }
    {
        let loader = position_loader(ctx.accounts.meteora_position.as_ref())?;
        let position = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        validation::validate_position_state(&position, &pool_key, &position_nft_mint_key)?;
        validation::validate_initial_permanent_lock(&position, lockable_liquidity)?;
    }

    let launch = &mut ctx.accounts.launch;
    launch.meteora_pool = pool_key;
    launch.meteora_position = ctx.accounts.meteora_position.key();
    launch.position_nft_mint = position_nft_mint_key;
    launch.position_nft_account = ctx.accounts.position_nft_account.key();
    launch.cumulative_base_deposited = actual_debits.base_amount;
    launch.cumulative_quote_deposited = actual_debits.quote_amount;
    launch.cumulative_liquidity_locked = lockable_liquidity;
    launch.mark_active()?;

    emit!(MeteoraPoolInitialized {
        launch: launch_key,
        pool: pool_key,
        position: ctx.accounts.meteora_position.key(),
        position_nft_mint: position_nft_mint_key,
        actual_base_debit: actual_debits.base_amount,
        actual_quote_debit: actual_debits.quote_amount,
        actual_rent_debit_lamports: actual_debits.authority_lamports,
        permanently_locked_liquidity: lockable_liquidity,
    });
    Ok(())
}

pub fn add_and_lock<'info>(
    ctx: Context<'info, AddAndLockMeteoraLiquidity<'info>>,
    liquidity_delta: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
) -> Result<()> {
    ctx.accounts.config.validate_version()?;
    ctx.accounts.launch.validate_version()?;
    ctx.accounts.launch.require_active()?;
    ctx.accounts.launch.validate_registered_identity()?;
    require!(
        ctx.accounts.launch.config_bump == ctx.accounts.config.config_bump
            && ctx.accounts.launch.protocol_authority_bump
                == ctx.accounts.config.protocol_authority_bump,
        AlignmentError::InvalidLaunch
    );
    fee::validate_liquidity_delta(liquidity_delta)?;

    let config_key = ctx.accounts.config.key();
    let launch_key = ctx.accounts.launch.key();
    let protocol_authority_key = ctx.accounts.protocol_authority.key();
    let base_mint_key = ctx.accounts.base_mint.key();
    let quote_mint_key = ctx.accounts.quote_mint.key();
    let base_token_program_key = ctx.accounts.base_token_program.key();
    let quote_token_program_key = ctx.accounts.quote_token_program.key();
    let pool_key = ctx.accounts.meteora_pool.key();
    let position_key = ctx.accounts.meteora_position.key();
    let position_nft_mint_key = ctx.accounts.position_nft_mint.key();
    let expected_native_reserve = native_wsol_rent_reserve()?;

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_meteora_program(&ctx.accounts.meteora_program)?;
    validation::validate_protocol_authority(
        &ctx.accounts.protocol_authority,
        &config_key,
        ctx.accounts.launch.protocol_authority_bump,
    )?;
    validation::validate_authority_reserve(
        ctx.accounts.protocol_authority.lamports(),
        ctx.accounts.config.min_authority_reserve_lamports,
    )?;
    pda::validate_event_authority_address(&ctx.accounts.meteora_event_authority.key())?;
    require_keys_eq!(
        pool_key,
        ctx.accounts.launch.meteora_pool,
        AlignmentError::InvalidMeteoraPool
    );
    require_keys_eq!(
        position_key,
        ctx.accounts.launch.meteora_position,
        AlignmentError::InvalidMeteoraPosition
    );
    require_keys_eq!(
        position_nft_mint_key,
        ctx.accounts.launch.position_nft_mint,
        AlignmentError::InvalidPositionNftMint
    );
    require_keys_eq!(
        ctx.accounts.position_nft_account.key(),
        ctx.accounts.launch.position_nft_account,
        AlignmentError::InvalidPositionNftAccount
    );
    pda::validate_wrapper_position_nft_mint(
        &position_nft_mint_key,
        &launch_key,
        ctx.accounts.launch.position_nft_mint_bump,
    )?;
    validation::validate_initialized_pool_account(
        &ctx.accounts.meteora_pool,
        &base_mint_key,
        &quote_mint_key,
    )?;
    validation::validate_initialized_position_account(
        &ctx.accounts.meteora_position,
        &position_nft_mint_key,
    )?;

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_before = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    validation::validate_position_nft_mint(
        &ctx.accounts.position_nft_mint,
        &launch_key,
        ctx.accounts.launch.position_nft_mint_bump,
        &pool_key,
    )?;
    validation::validate_position_nft_account(
        &ctx.accounts.position_nft_account.to_account_info(),
        &position_nft_mint_key,
        &protocol_authority_key,
    )?;
    let base_vault_before = validation::validate_base_vault(
        &ctx.accounts.base_vault.to_account_info(),
        &base_mint_key,
        &base_token_program_key,
        &pool_key,
    )?;
    let quote_vault_before = validation::validate_wsol_vault(
        &ctx.accounts.quote_vault.to_account_info(),
        &pool_key,
        expected_native_reserve,
    )?;

    let now = current_timestamp()?;
    let (pool_liquidity_before, pool_locked_before, vault_accounting_before) = {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        fee::validate_frozen_pool(
            &pool,
            FrozenPoolExpectations {
                creator: protocol_authority_key,
                base_mint: base_mint_key,
                quote_mint: WSOL_MINT,
                base_vault: ctx.accounts.base_vault.key(),
                quote_vault: ctx.accounts.quote_vault.key(),
                base_token_program: base_token_program_key,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                activation_point_floor: 0,
                activation_point_ceiling: now,
            },
        )?;
        let vault_accounting = fee::capture_compounding_vault_snapshot(
            &pool,
            base_vault_before,
            quote_vault_before.synchronized_amount,
        )?;
        (
            pool.liquidity,
            pool.permanent_lock_liquidity,
            vault_accounting,
        )
    };
    let permanently_locked_before = {
        let loader = position_loader(ctx.accounts.meteora_position.as_ref())?;
        let position = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        validation::validate_position_state(&position, &pool_key, &position_nft_mint_key)?;
        require_eq!(
            position.unlocked_liquidity,
            0,
            AlignmentError::UnlockedLiquidityRemains
        );
        require_eq!(
            position.vested_liquidity,
            0,
            AlignmentError::PermanentLockMismatch
        );
        position.permanent_locked_liquidity
    };
    require_eq!(
        permanently_locked_before,
        ctx.accounts.launch.cumulative_liquidity_locked,
        AlignmentError::PermanentLockMismatch
    );
    require!(
        pool_locked_before >= permanently_locked_before,
        AlignmentError::PermanentLockMismatch
    );
    let before = snapshot::capture_funding_snapshot(
        &ctx.accounts.protocol_authority,
        &ctx.accounts.base_source.to_account_info(),
        quote_source_before,
    )?;

    let protocol_bump = [ctx.accounts.launch.protocol_authority_bump];
    let protocol_seeds: &[&[u8]] = &[PROTOCOL_AUTHORITY_SEED, config_key.as_ref(), &protocol_bump];
    let signer_seeds: &[&[&[u8]]] = &[protocol_seeds];
    cpi::add_liquidity(
        ctx.accounts,
        cp_amm::AddLiquidityParameters {
            liquidity_delta,
            token_a_amount_threshold: max_base_debit,
            token_b_amount_threshold: max_quote_debit,
        },
        signer_seeds,
    )?;

    {
        let loader = position_loader(ctx.accounts.meteora_position.as_ref())?;
        let position = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        require_eq!(
            position.unlocked_liquidity,
            liquidity_delta,
            AlignmentError::PermanentLockMismatch
        );
        require_eq!(
            position.permanent_locked_liquidity,
            permanently_locked_before,
            AlignmentError::PermanentLockMismatch
        );
        validation::validate_position_state(&position, &pool_key, &position_nft_mint_key)?;
    }
    {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        require_eq!(
            pool.liquidity,
            pool_liquidity_before
                .checked_add(liquidity_delta)
                .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?,
            AlignmentError::MeteoraPostconditionFailed
        );
        require_eq!(
            pool.permanent_lock_liquidity,
            pool_locked_before,
            AlignmentError::PermanentLockMismatch
        );
    }
    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_before_lock = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_source_before_lock.unsynchronized_lamport_surplus,
        before.quote_source_unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let base_vault_before_lock = validation::validate_base_vault(
        &ctx.accounts.base_vault.to_account_info(),
        &base_mint_key,
        &base_token_program_key,
        &pool_key,
    )?;
    let quote_vault_before_lock = validation::validate_wsol_vault(
        &ctx.accounts.quote_vault.to_account_info(),
        &pool_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_vault_before_lock.unsynchronized_lamport_surplus,
        quote_vault_before.unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        fee::validate_frozen_pool(
            &pool,
            FrozenPoolExpectations {
                creator: protocol_authority_key,
                base_mint: base_mint_key,
                quote_mint: WSOL_MINT,
                base_vault: ctx.accounts.base_vault.key(),
                quote_vault: ctx.accounts.quote_vault.key(),
                base_token_program: base_token_program_key,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                activation_point_floor: 0,
                activation_point_ceiling: current_timestamp()?,
            },
        )?;
        let vault_accounting_before_lock = fee::capture_compounding_vault_snapshot(
            &pool,
            base_vault_before_lock,
            quote_vault_before_lock.synchronized_amount,
        )?;
        fee::validate_preserved_vault_surplus(
            vault_accounting_before.surpluses(),
            vault_accounting_before_lock.surpluses(),
        )?;
    }
    validation::validate_meteora_program(&ctx.accounts.meteora_program)?;
    validation::validate_protocol_authority(
        &ctx.accounts.protocol_authority,
        &config_key,
        ctx.accounts.launch.protocol_authority_bump,
    )?;
    pda::validate_event_authority_address(&ctx.accounts.meteora_event_authority.key())?;
    validation::validate_initialized_pool_account(
        &ctx.accounts.meteora_pool,
        &base_mint_key,
        &quote_mint_key,
    )?;
    validation::validate_initialized_position_account(
        &ctx.accounts.meteora_position,
        &position_nft_mint_key,
    )?;
    validation::validate_position_nft_account(
        &ctx.accounts.position_nft_account.to_account_info(),
        &position_nft_mint_key,
        &protocol_authority_key,
    )?;
    cpi::permanent_lock_added(ctx.accounts, liquidity_delta, signer_seeds)?;

    let quote_source_after = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    let after = snapshot::capture_funding_snapshot(
        &ctx.accounts.protocol_authority,
        &ctx.accounts.base_source.to_account_info(),
        quote_source_after,
    )?;
    let actual_debits = snapshot::calculate_actual_debits(before, after)?;
    snapshot::enforce_token_debit_limits(actual_debits, max_base_debit, max_quote_debit)?;
    require_eq!(
        actual_debits.authority_lamports,
        0,
        AlignmentError::MeteoraPostconditionFailed
    );

    validate_registered_mint_boundary(
        &ctx.accounts.launch,
        &ctx.accounts.base_mint.to_account_info(),
        &ctx.accounts.quote_mint.to_account_info(),
        &base_token_program_key,
        &quote_token_program_key,
        &ctx.accounts.base_badge,
        &ctx.accounts.quote_badge,
    )?;
    validation::validate_canonical_base_source_account(
        &ctx.accounts.base_source.to_account_info(),
        &protocol_authority_key,
        &base_mint_key,
        &base_token_program_key,
    )?;
    let quote_source_final = validation::validate_canonical_wsol_source_account(
        &ctx.accounts.quote_source.to_account_info(),
        &protocol_authority_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_source_final.unsynchronized_lamport_surplus,
        before.quote_source_unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let base_vault_after = validation::validate_base_vault(
        &ctx.accounts.base_vault.to_account_info(),
        &base_mint_key,
        &base_token_program_key,
        &pool_key,
    )?;
    let quote_vault_after = validation::validate_wsol_vault(
        &ctx.accounts.quote_vault.to_account_info(),
        &pool_key,
        expected_native_reserve,
    )?;
    require_eq!(
        quote_vault_after.unsynchronized_lamport_surplus,
        quote_vault_before.unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );
    {
        let loader = position_loader(ctx.accounts.meteora_position.as_ref())?;
        let position = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        validation::validate_position_state(&position, &pool_key, &position_nft_mint_key)?;
        validation::validate_add_lock_transition(
            &position,
            permanently_locked_before,
            liquidity_delta,
        )?;
        require_eq!(
            position.vested_liquidity,
            0,
            AlignmentError::PermanentLockMismatch
        );
    }
    {
        let loader = pool_loader(ctx.accounts.meteora_pool.as_ref())?;
        let pool = loader
            .load()
            .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
        fee::validate_frozen_pool(
            &pool,
            FrozenPoolExpectations {
                creator: protocol_authority_key,
                base_mint: base_mint_key,
                quote_mint: WSOL_MINT,
                base_vault: ctx.accounts.base_vault.key(),
                quote_vault: ctx.accounts.quote_vault.key(),
                base_token_program: base_token_program_key,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                activation_point_floor: 0,
                activation_point_ceiling: current_timestamp()?,
            },
        )?;
        let vault_accounting_after = fee::capture_compounding_vault_snapshot(
            &pool,
            base_vault_after,
            quote_vault_after.synchronized_amount,
        )?;
        fee::validate_preserved_vault_surplus(
            vault_accounting_before.surpluses(),
            vault_accounting_after.surpluses(),
        )?;
        require!(
            pool.liquidity
                == pool_liquidity_before
                    .checked_add(liquidity_delta)
                    .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?
                && pool.permanent_lock_liquidity
                    == pool_locked_before
                        .checked_add(liquidity_delta)
                        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?,
            AlignmentError::MeteoraPostconditionFailed
        );
    }

    let (cumulative_base, cumulative_quote) = snapshot::checked_add_deposits(
        ctx.accounts.launch.cumulative_base_deposited,
        ctx.accounts.launch.cumulative_quote_deposited,
        actual_debits,
    )?;
    let cumulative_locked = snapshot::checked_add_locked_liquidity(
        ctx.accounts.launch.cumulative_liquidity_locked,
        liquidity_delta,
    )?;
    ctx.accounts.launch.cumulative_base_deposited = cumulative_base;
    ctx.accounts.launch.cumulative_quote_deposited = cumulative_quote;
    ctx.accounts.launch.cumulative_liquidity_locked = cumulative_locked;

    emit!(MeteoraLiquidityAddedAndLocked {
        launch: launch_key,
        pool: pool_key,
        position: position_key,
        actual_base_debit: actual_debits.base_amount,
        actual_quote_debit: actual_debits.quote_amount,
        permanently_locked_liquidity_delta: liquidity_delta,
    });
    Ok(())
}
