use anchor_lang::prelude::*;

#[event]
pub struct MeteoraPoolInitialized {
    pub launch: Pubkey,
    pub pool: Pubkey,
    pub position: Pubkey,
    pub position_nft_mint: Pubkey,
    pub actual_base_debit: u64,
    pub actual_quote_debit: u64,
    pub actual_rent_debit_lamports: u64,
    pub permanently_locked_liquidity: u128,
}

#[event]
pub struct MeteoraLiquidityAddedAndLocked {
    pub launch: Pubkey,
    pub pool: Pubkey,
    pub position: Pubkey,
    pub actual_base_debit: u64,
    pub actual_quote_debit: u64,
    pub permanently_locked_liquidity_delta: u128,
}
