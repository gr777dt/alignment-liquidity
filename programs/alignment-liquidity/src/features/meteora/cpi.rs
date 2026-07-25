use anchor_lang::prelude::*;

use super::accounts::{AddAndLockMeteoraLiquidity, InitializeMeteoraCompoundingPool};

/// Invoke the exact pinned Meteora customizable-pool initializer. Both the
/// System-owned protocol authority and wrapper-owned position mint PDA are
/// represented in `signer_seeds`.
pub fn initialize_customizable_pool<'a, 'b, 'c, 'info>(
    accounts: &InitializeMeteoraCompoundingPool<'info>,
    params: cp_amm::InitializeCustomizablePoolParameters,
    signer_seeds: &'a [&'b [&'c [u8]]],
) -> Result<()> {
    let cpi_accounts = cp_amm::cpi::accounts::InitializeCustomizablePoolCtx {
        creator: accounts.protocol_authority.to_account_info(),
        position_nft_mint: accounts.position_nft_mint.to_account_info(),
        position_nft_account: accounts.position_nft_account.to_account_info(),
        payer: accounts.protocol_authority.to_account_info(),
        pool_authority: accounts.meteora_pool_authority.to_account_info(),
        pool: accounts.meteora_pool.to_account_info(),
        position: accounts.meteora_position.to_account_info(),
        token_a_mint: accounts.base_mint.to_account_info(),
        token_b_mint: accounts.quote_mint.to_account_info(),
        token_a_vault: accounts.base_vault.to_account_info(),
        token_b_vault: accounts.quote_vault.to_account_info(),
        payer_token_a: accounts.base_source.to_account_info(),
        payer_token_b: accounts.quote_source.to_account_info(),
        token_a_program: accounts.base_token_program.to_account_info(),
        token_b_program: accounts.quote_token_program.to_account_info(),
        token_2022_program: accounts.token_2022_program.to_account_info(),
        system_program: accounts.system_program.to_account_info(),
        event_authority: accounts.meteora_event_authority.to_account_info(),
        program: accounts.meteora_program.to_account_info(),
    };
    let cpi_context = CpiContext::new_with_signer(cp_amm::ID, cpi_accounts, signer_seeds)
        .with_remaining_accounts(vec![
            accounts.base_badge.to_account_info(),
            accounts.quote_badge.to_account_info(),
        ]);

    cp_amm::cpi::initialize_customizable_pool(cpi_context, params)
}

/// Add liquidity using Meteora's native maximum-token thresholds.
pub fn add_liquidity<'a, 'b, 'c, 'info>(
    accounts: &AddAndLockMeteoraLiquidity<'info>,
    params: cp_amm::AddLiquidityParameters,
    signer_seeds: &'a [&'b [&'c [u8]]],
) -> Result<()> {
    let cpi_accounts = cp_amm::cpi::accounts::AddLiquidityCtx {
        pool: accounts.meteora_pool.to_account_info(),
        position: accounts.meteora_position.to_account_info(),
        token_a_account: accounts.base_source.to_account_info(),
        token_b_account: accounts.quote_source.to_account_info(),
        token_a_vault: accounts.base_vault.to_account_info(),
        token_b_vault: accounts.quote_vault.to_account_info(),
        token_a_mint: accounts.base_mint.to_account_info(),
        token_b_mint: accounts.quote_mint.to_account_info(),
        position_nft_account: accounts.position_nft_account.to_account_info(),
        signer: accounts.protocol_authority.to_account_info(),
        token_a_program: accounts.base_token_program.to_account_info(),
        token_b_program: accounts.quote_token_program.to_account_info(),
        event_authority: accounts.meteora_event_authority.to_account_info(),
        program: accounts.meteora_program.to_account_info(),
    };

    cp_amm::cpi::add_liquidity(
        CpiContext::new_with_signer(cp_amm::ID, cpi_accounts, signer_seeds),
        params,
    )
}

/// Permanently move the requested liquidity from unlocked state to the
/// position's permanent-lock bucket.
pub fn permanent_lock_initial<'a, 'b, 'c, 'info>(
    accounts: &InitializeMeteoraCompoundingPool<'info>,
    liquidity: u128,
    signer_seeds: &'a [&'b [&'c [u8]]],
) -> Result<()> {
    let cpi_accounts = cp_amm::cpi::accounts::PermanentLockPositionCtx {
        pool: accounts.meteora_pool.to_account_info(),
        position: accounts.meteora_position.to_account_info(),
        position_nft_account: accounts.position_nft_account.to_account_info(),
        signer: accounts.protocol_authority.to_account_info(),
        event_authority: accounts.meteora_event_authority.to_account_info(),
        program: accounts.meteora_program.to_account_info(),
    };

    cp_amm::cpi::permanent_lock_position(
        CpiContext::new_with_signer(cp_amm::ID, cpi_accounts, signer_seeds),
        liquidity,
    )
}

/// Permanent-lock CPI for an existing position.
pub fn permanent_lock_added<'a, 'b, 'c, 'info>(
    accounts: &AddAndLockMeteoraLiquidity<'info>,
    liquidity: u128,
    signer_seeds: &'a [&'b [&'c [u8]]],
) -> Result<()> {
    let cpi_accounts = cp_amm::cpi::accounts::PermanentLockPositionCtx {
        pool: accounts.meteora_pool.to_account_info(),
        position: accounts.meteora_position.to_account_info(),
        position_nft_account: accounts.position_nft_account.to_account_info(),
        signer: accounts.protocol_authority.to_account_info(),
        event_authority: accounts.meteora_event_authority.to_account_info(),
        program: accounts.meteora_program.to_account_info(),
    };

    cp_amm::cpi::permanent_lock_position(
        CpiContext::new_with_signer(cp_amm::ID, cpi_accounts, signer_seeds),
        liquidity,
    )
}
