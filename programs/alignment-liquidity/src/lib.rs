// Anchor 1.0.2's generated dispatch expands through deliberately diverging
// expressions. This crate-level scope is required because the procedural macro
// does not preserve an item-level allowance on the generated entrypoint.
#![allow(clippy::diverging_sub_expression)]

pub mod core;
pub mod features;

use anchor_lang::prelude::*;

pub use core::errors::AlignmentError;
pub(crate) use features::config::__client_accounts_initialize_config;
pub(crate) use features::launch::__client_accounts_initialize_launch;
pub(crate) use features::meteora::accounts::{
    __client_accounts_add_and_lock_meteora_liquidity,
    __client_accounts_initialize_meteora_compounding_pool,
};
pub use features::{
    config::{InitializeConfig, ProtocolConfig},
    launch::{InitializeLaunch, Launch, LaunchStatus, MintProfile},
    meteora::{AddAndLockMeteoraLiquidity, InitializeMeteoraCompoundingPool},
};

declare_id!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");

#[program]
pub mod alignment_liquidity {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        min_authority_reserve_lamports: u64,
        operational_authority: Pubkey,
    ) -> Result<()> {
        features::config::initialize(ctx, min_authority_reserve_lamports, operational_authority)
    }

    pub fn initialize_launch(ctx: Context<InitializeLaunch>) -> Result<()> {
        features::launch::initialize(ctx)
    }

    pub fn initialize_meteora_compounding_pool<'info>(
        ctx: Context<'info, InitializeMeteoraCompoundingPool<'info>>,
        init_sqrt_price: u128,
        initial_liquidity: u128,
        max_base_debit: u64,
        max_quote_debit: u64,
        max_rent_debit_lamports: u64,
    ) -> Result<()> {
        features::meteora::initialize_pool(
            ctx,
            init_sqrt_price,
            initial_liquidity,
            max_base_debit,
            max_quote_debit,
            max_rent_debit_lamports,
        )
    }

    pub fn add_and_lock_meteora_liquidity<'info>(
        ctx: Context<'info, AddAndLockMeteoraLiquidity<'info>>,
        liquidity_delta: u128,
        max_base_debit: u64,
        max_quote_debit: u64,
    ) -> Result<()> {
        features::meteora::add_and_lock(ctx, liquidity_delta, max_base_debit, max_quote_debit)
    }
}
