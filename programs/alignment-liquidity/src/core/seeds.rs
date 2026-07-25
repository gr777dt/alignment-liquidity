use anchor_lang::prelude::Pubkey;

/// Global protocol configuration PDA: `[b"config"]`.
pub const CONFIG_SEED: &[u8] = b"config";

/// Per-base-mint launch PDA: `[b"launch", base_mint]`.
pub const LAUNCH_SEED: &[u8] = b"launch";

/// System-owned signing authority PDA: `[b"protocol_authority", config]`.
pub const PROTOCOL_AUTHORITY_SEED: &[u8] = b"protocol_authority";

/// Wrapper-controlled Meteora position-NFT mint:
/// `[b"meteora_position_nft", launch]`.
pub const POSITION_NFT_MINT_SEED: &[u8] = b"meteora_position_nft";

pub fn find_config(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[CONFIG_SEED], program_id)
}

pub fn find_launch(program_id: &Pubkey, base_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[LAUNCH_SEED, base_mint.as_ref()], program_id)
}

pub fn find_protocol_authority(program_id: &Pubkey, config: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[PROTOCOL_AUTHORITY_SEED, config.as_ref()], program_id)
}

pub fn find_position_nft_mint(program_id: &Pubkey, launch: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[POSITION_NFT_MINT_SEED, launch.as_ref()], program_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_use_the_frozen_seed_model() {
        let program_id = Pubkey::new_unique();
        let base_mint = Pubkey::new_unique();
        let (config, config_bump) = find_config(&program_id);
        let (launch, launch_bump) = find_launch(&program_id, &base_mint);
        let (authority, authority_bump) = find_protocol_authority(&program_id, &config);
        let (position_nft_mint, position_nft_mint_bump) =
            find_position_nft_mint(&program_id, &launch);

        assert_eq!(
            Pubkey::create_program_address(&[CONFIG_SEED, &[config_bump]], &program_id,).unwrap(),
            config
        );
        assert_eq!(
            Pubkey::create_program_address(
                &[LAUNCH_SEED, base_mint.as_ref(), &[launch_bump]],
                &program_id,
            )
            .unwrap(),
            launch
        );
        assert_eq!(
            Pubkey::create_program_address(
                &[PROTOCOL_AUTHORITY_SEED, config.as_ref(), &[authority_bump],],
                &program_id,
            )
            .unwrap(),
            authority
        );
        assert_eq!(
            Pubkey::create_program_address(
                &[
                    POSITION_NFT_MINT_SEED,
                    launch.as_ref(),
                    &[position_nft_mint_bump],
                ],
                &program_id,
            )
            .unwrap(),
            position_nft_mint
        );
    }
}
