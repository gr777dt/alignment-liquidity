use solana_pubkey::Pubkey;

use super::constants::{ALIGNMENT_LIQUIDITY_ID, CP_AMM_ID, UPGRADEABLE_LOADER_ID};

pub fn wrapper_program_data() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[ALIGNMENT_LIQUIDITY_ID.as_ref()], &UPGRADEABLE_LOADER_ID)
}

pub fn protocol_config() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID)
}

pub fn launch(base_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"launch", base_mint.as_ref()], &ALIGNMENT_LIQUIDITY_ID)
}

pub fn protocol_authority(config: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"protocol_authority", config.as_ref()],
        &ALIGNMENT_LIQUIDITY_ID,
    )
}

pub fn wrapper_position_mint(launch: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"meteora_position_nft", launch.as_ref()],
        &ALIGNMENT_LIQUIDITY_ID,
    )
}

pub fn customizable_pool(mint_a: &Pubkey, mint_b: &Pubkey) -> (Pubkey, u8) {
    let (high, low) = if mint_a.to_bytes() > mint_b.to_bytes() {
        (mint_a, mint_b)
    } else {
        (mint_b, mint_a)
    };
    Pubkey::find_program_address(&[b"cpool", high.as_ref(), low.as_ref()], &CP_AMM_ID)
}

pub fn pool_authority() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"pool_authority"], &CP_AMM_ID)
}

pub fn pool_vault(mint: &Pubkey, pool: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"token_vault", mint.as_ref(), pool.as_ref()], &CP_AMM_ID)
}

pub fn position(position_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"position", position_mint.as_ref()], &CP_AMM_ID)
}

pub fn position_nft_account(position_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"position_nft_account", position_mint.as_ref()],
        &CP_AMM_ID,
    )
}

pub fn token_badge(mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"token_badge", mint.as_ref()], &CP_AMM_ID)
}

pub fn event_authority() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"__event_authority"], &CP_AMM_ID)
}

pub fn associated_token_account(owner: &Pubkey, mint: &Pubkey, token_program: &Pubkey) -> Pubkey {
    spl_associated_token_account::get_associated_token_address_with_program_id(
        owner,
        mint,
        token_program,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::constants::{
        CP_AMM_EVENT_AUTHORITY, CP_AMM_POOL_AUTHORITY, LEGACY_TOKEN_PROGRAM, PROTOCOL_AUTHORITY,
        PROTOCOL_AUTHORITY_BUMP, PROTOCOL_AUTHORITY_WSOL_ATA, PROTOCOL_CONFIG,
        PROTOCOL_CONFIG_BUMP, UNSUPPORTED_TOKEN_2022_BADGE, UNSUPPORTED_TOKEN_2022_MINT,
        WRAPPER_PROGRAM_DATA, WRAPPER_PROGRAM_DATA_BUMP, WSOL_BADGE_SENTINEL,
        WSOL_BADGE_SENTINEL_BUMP, WSOL_MINT,
    };

    #[test]
    fn frozen_meteora_authorities_match_derivation() {
        assert_eq!(pool_authority().0, CP_AMM_POOL_AUTHORITY);
        assert_eq!(event_authority().0, CP_AMM_EVENT_AUTHORITY);
    }

    #[test]
    fn frozen_badge_matches_derivation() {
        assert_eq!(
            token_badge(&UNSUPPORTED_TOKEN_2022_MINT).0,
            UNSUPPORTED_TOKEN_2022_BADGE
        );
    }

    #[test]
    fn frozen_protocol_and_wsol_addresses_match_derivations() {
        let (program_data, program_data_bump) = wrapper_program_data();
        assert_eq!(program_data, WRAPPER_PROGRAM_DATA);
        assert_eq!(program_data_bump, WRAPPER_PROGRAM_DATA_BUMP);

        let (config, config_bump) = protocol_config();
        assert_eq!(config, PROTOCOL_CONFIG);
        assert_eq!(config_bump, PROTOCOL_CONFIG_BUMP);

        let (authority, authority_bump) = protocol_authority(&config);
        assert_eq!(authority, PROTOCOL_AUTHORITY);
        assert_eq!(authority_bump, PROTOCOL_AUTHORITY_BUMP);
        assert_eq!(
            associated_token_account(&authority, &WSOL_MINT, &LEGACY_TOKEN_PROGRAM),
            PROTOCOL_AUTHORITY_WSOL_ATA
        );

        let (sentinel, sentinel_bump) = token_badge(&WSOL_MINT);
        assert_eq!(sentinel, WSOL_BADGE_SENTINEL);
        assert_eq!(sentinel_bump, WSOL_BADGE_SENTINEL_BUMP);
    }
}
