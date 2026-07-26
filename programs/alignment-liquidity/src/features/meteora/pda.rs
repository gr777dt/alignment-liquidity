use anchor_lang::{prelude::*, pubkey};

use crate::{
    core::{
        constants::WSOL_MINT,
        errors::AlignmentError,
        seeds::{find_position_nft_mint, find_protocol_authority},
    },
    ID,
};

pub const CUSTOMIZABLE_POOL_SEED: &[u8] = b"cpool";
pub const METEORA_POSITION_SEED: &[u8] = b"position";
pub const POSITION_NFT_ACCOUNT_SEED: &[u8] = b"position_nft_account";
pub const TOKEN_VAULT_SEED: &[u8] = b"token_vault";
pub const TOKEN_BADGE_SEED: &[u8] = b"token_badge";
pub const POOL_AUTHORITY_SEED: &[u8] = b"pool_authority";
pub const EVENT_AUTHORITY_SEED: &[u8] = b"__event_authority";

/// Canonical Meteora TokenBadge PDA supplied for WSOL. Legacy WSOL does not
/// require initialized badge data, but the account address remains fixed.
pub const WSOL_BADGE_SENTINEL: Pubkey = pubkey!("8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanonicalMeteoraAccounts {
    pub pool: Pubkey,
    pub pool_bump: u8,
    pub position: Pubkey,
    pub position_bump: u8,
    pub position_nft_account: Pubkey,
    pub position_nft_account_bump: u8,
    pub base_vault: Pubkey,
    pub base_vault_bump: u8,
    pub quote_vault: Pubkey,
    pub quote_vault_bump: u8,
    pub base_badge: Pubkey,
    pub base_badge_bump: u8,
    pub quote_badge: Pubkey,
    pub quote_badge_bump: u8,
}

fn ordered_mint_bytes(mint_a: &Pubkey, mint_b: &Pubkey) -> ([u8; 32], [u8; 32]) {
    let a = mint_a.to_bytes();
    let b = mint_b.to_bytes();
    if a > b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Meteora's customizable-pool PDA is unordered even though the stored pool
/// state preserves the caller's token-A/token-B orientation.
pub fn find_customizable_pool(mint_a: &Pubkey, mint_b: &Pubkey) -> (Pubkey, u8) {
    let (maximum, minimum) = ordered_mint_bytes(mint_a, mint_b);
    Pubkey::find_program_address(&[CUSTOMIZABLE_POOL_SEED, &maximum, &minimum], &cp_amm::ID)
}

pub fn find_meteora_position(position_nft_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[METEORA_POSITION_SEED, position_nft_mint.as_ref()],
        &cp_amm::ID,
    )
}

pub fn find_meteora_position_nft_account(position_nft_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[POSITION_NFT_ACCOUNT_SEED, position_nft_mint.as_ref()],
        &cp_amm::ID,
    )
}

pub fn find_meteora_token_vault(mint: &Pubkey, pool: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[TOKEN_VAULT_SEED, mint.as_ref(), pool.as_ref()],
        &cp_amm::ID,
    )
}

pub fn find_meteora_token_badge(mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[TOKEN_BADGE_SEED, mint.as_ref()], &cp_amm::ID)
}

pub fn find_meteora_pool_authority() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[POOL_AUTHORITY_SEED], &cp_amm::ID)
}

pub fn find_meteora_event_authority() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[EVENT_AUTHORITY_SEED], &cp_amm::ID)
}

pub fn find_wrapper_protocol_authority(config: &Pubkey) -> (Pubkey, u8) {
    find_protocol_authority(&ID, config)
}

pub fn find_wrapper_position_nft_mint(launch: &Pubkey) -> (Pubkey, u8) {
    find_position_nft_mint(&ID, launch)
}

pub fn derive_canonical_meteora_accounts(
    base_mint: &Pubkey,
    quote_mint: &Pubkey,
    position_nft_mint: &Pubkey,
) -> CanonicalMeteoraAccounts {
    let (pool, pool_bump) = find_customizable_pool(base_mint, quote_mint);
    let (position, position_bump) = find_meteora_position(position_nft_mint);
    let (position_nft_account, position_nft_account_bump) =
        find_meteora_position_nft_account(position_nft_mint);
    let (base_vault, base_vault_bump) = find_meteora_token_vault(base_mint, &pool);
    let (quote_vault, quote_vault_bump) = find_meteora_token_vault(quote_mint, &pool);
    let (base_badge, base_badge_bump) = find_meteora_token_badge(base_mint);
    let (quote_badge, quote_badge_bump) = find_meteora_token_badge(quote_mint);

    CanonicalMeteoraAccounts {
        pool,
        pool_bump,
        position,
        position_bump,
        position_nft_account,
        position_nft_account_bump,
        base_vault,
        base_vault_bump,
        quote_vault,
        quote_vault_bump,
        base_badge,
        base_badge_bump,
        quote_badge,
        quote_badge_bump,
    }
}

pub fn validate_pool_address(
    supplied: &Pubkey,
    base_mint: &Pubkey,
    quote_mint: &Pubkey,
) -> Result<u8> {
    let (expected, bump) = find_customizable_pool(base_mint, quote_mint);
    require_keys_eq!(*supplied, expected, AlignmentError::InvalidMeteoraPool);
    Ok(bump)
}

pub fn validate_position_address(supplied: &Pubkey, position_nft_mint: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_position(position_nft_mint);
    require_keys_eq!(*supplied, expected, AlignmentError::InvalidMeteoraPosition);
    Ok(bump)
}

pub fn validate_position_nft_account_address(
    supplied: &Pubkey,
    position_nft_mint: &Pubkey,
) -> Result<u8> {
    let (expected, bump) = find_meteora_position_nft_account(position_nft_mint);
    require_keys_eq!(
        *supplied,
        expected,
        AlignmentError::InvalidPositionNftAccount
    );
    Ok(bump)
}

pub fn validate_token_vault_address(supplied: &Pubkey, mint: &Pubkey, pool: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_token_vault(mint, pool);
    require_keys_eq!(*supplied, expected, AlignmentError::InvalidMeteoraVault);
    Ok(bump)
}

pub fn validate_wsol_vault_address(supplied: &Pubkey, pool: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_token_vault(&WSOL_MINT, pool);
    require_keys_eq!(*supplied, expected, AlignmentError::InvalidWsolVault);
    Ok(bump)
}

pub fn validate_token_badge_address(supplied: &Pubkey, mint: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_token_badge(mint);
    require_keys_eq!(
        *supplied,
        expected,
        AlignmentError::InvalidTokenBadgeAddress
    );
    Ok(bump)
}

pub fn validate_wsol_badge_sentinel(supplied: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_token_badge(&WSOL_MINT);
    require!(
        expected == WSOL_BADGE_SENTINEL && *supplied == WSOL_BADGE_SENTINEL,
        AlignmentError::InvalidWsolBadgeSentinel
    );
    Ok(bump)
}

pub fn validate_pool_authority_address(supplied: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_pool_authority();
    require_keys_eq!(
        *supplied,
        expected,
        AlignmentError::InvalidMeteoraPoolAuthority
    );
    Ok(bump)
}

pub fn validate_event_authority_address(supplied: &Pubkey) -> Result<u8> {
    let (expected, bump) = find_meteora_event_authority();
    require_keys_eq!(
        *supplied,
        expected,
        AlignmentError::InvalidMeteoraEventAuthority
    );
    Ok(bump)
}

pub fn validate_wrapper_protocol_authority(
    supplied: &Pubkey,
    config: &Pubkey,
    supplied_bump: u8,
) -> Result<()> {
    let (expected, bump) = find_wrapper_protocol_authority(config);
    require!(
        *supplied == expected && supplied_bump == bump,
        AlignmentError::InvalidProtocolAuthority
    );
    Ok(())
}

pub fn validate_wrapper_position_nft_mint(
    supplied: &Pubkey,
    launch: &Pubkey,
    supplied_bump: u8,
) -> Result<()> {
    let (expected, bump) = find_wrapper_position_nft_mint(launch);
    require!(
        *supplied == expected && supplied_bump == bump,
        AlignmentError::InvalidPositionNftMint
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customizable_pool_is_unordered() {
        let mint_a = Pubkey::new_unique();
        let mint_b = Pubkey::new_unique();
        assert_eq!(
            find_customizable_pool(&mint_a, &mint_b),
            find_customizable_pool(&mint_b, &mint_a)
        );
    }

    #[test]
    fn fixed_wsol_vault_and_badge_use_canonical_derivations() {
        let base_mint = Pubkey::new_unique();
        let pool = find_customizable_pool(&base_mint, &WSOL_MINT).0;
        let wsol_vault = find_meteora_token_vault(&WSOL_MINT, &pool).0;

        assert!(validate_wsol_vault_address(&wsol_vault, &pool).is_ok());
        assert!(validate_wsol_vault_address(&Pubkey::new_unique(), &pool).is_err());
        assert!(validate_wsol_badge_sentinel(&WSOL_BADGE_SENTINEL).is_ok());
        assert!(validate_wsol_badge_sentinel(&Pubkey::new_unique()).is_err());
    }

    #[test]
    fn shared_wsol_badge_derivation_matches_frozen_sentinel() {
        let (badge, bump) = find_meteora_token_badge(&WSOL_MINT);
        assert_eq!(badge, WSOL_BADGE_SENTINEL);
        assert_eq!(bump, 255);
    }

    #[test]
    fn pinned_constant_pdas_match_upstream_exports() {
        assert_eq!(
            find_meteora_pool_authority().0,
            cp_amm::const_pda::pool_authority::ID
        );
        assert_eq!(
            find_meteora_event_authority().0.to_bytes(),
            cp_amm::const_pda::EVENT_AUTHORITY_AND_BUMP.0
        );
    }
}
