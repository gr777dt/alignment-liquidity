use solana_client::rpc_client::RpcClient;
use solana_keypair::Keypair;
use solana_signer::Signer;

use super::{
    constants::{
        CP_AMM_ID, FIXTURE_AUTHORITY, TOKEN_BADGE_ACCOUNT_LEN, TOKEN_BADGE_DISCRIMINATOR,
        UNSUPPORTED_MINT_ACCOUNT_LEN, UNSUPPORTED_TOKEN_2022_BADGE, UNSUPPORTED_TOKEN_2022_MINT,
    },
    pda, rpc, SupportResult,
};

pub const FIXTURE_AUTHORITY_SEED: [u8; 32] = [
    5, 19, 166, 192, 213, 53, 169, 67, 213, 221, 203, 152, 109, 138, 157, 190, 50, 245, 200, 144,
    109, 191, 111, 137, 23, 252, 135, 141, 110, 217, 149, 166,
];

pub fn fixture_authority() -> Keypair {
    let keypair = Keypair::new_from_array(FIXTURE_AUTHORITY_SEED);
    assert_eq!(keypair.pubkey(), FIXTURE_AUTHORITY);
    keypair
}

pub fn assert_unsupported_mint_and_badge_loaded(rpc_client: &RpcClient) -> SupportResult<()> {
    let mint = rpc::account(rpc_client, &UNSUPPORTED_TOKEN_2022_MINT)?;
    if mint.owner != spl_token_2022::ID {
        return Err(format!(
            "unsupported fixture mint has owner {}, expected {}",
            mint.owner,
            spl_token_2022::ID
        )
        .into());
    }
    if mint.data.len() != UNSUPPORTED_MINT_ACCOUNT_LEN {
        return Err(format!(
            "unsupported fixture mint has {} data bytes, expected {}",
            mint.data.len(),
            UNSUPPORTED_MINT_ACCOUNT_LEN
        )
        .into());
    }
    if mint.data.get(165) != Some(&1)
        || mint.data.get(166..168) != Some([3_u8, 0].as_slice())
        || mint.data.get(168..170) != Some([32_u8, 0].as_slice())
    {
        return Err("unsupported fixture mint does not contain MintCloseAuthority".into());
    }

    let (expected_badge, _) = pda::token_badge(&UNSUPPORTED_TOKEN_2022_MINT);
    if expected_badge != UNSUPPORTED_TOKEN_2022_BADGE {
        return Err("compiled unsupported badge address is not canonical".into());
    }
    let badge = rpc::account(rpc_client, &UNSUPPORTED_TOKEN_2022_BADGE)?;
    if badge.owner != CP_AMM_ID {
        return Err(format!(
            "fixture badge has owner {}, expected {}",
            badge.owner, CP_AMM_ID
        )
        .into());
    }
    if badge.data.len() != TOKEN_BADGE_ACCOUNT_LEN
        || badge.data.get(..8) != Some(TOKEN_BADGE_DISCRIMINATOR.as_slice())
        || badge.data.get(8..40) != Some(UNSUPPORTED_TOKEN_2022_MINT.as_ref())
    {
        return Err("fixture badge has invalid discriminator or mint".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use alignment_liquidity::features::meteora::{
        pda::find_meteora_token_badge, validation::validate_mint_and_badge,
    };
    use anchor_lang::{
        prelude::AccountInfo,
        solana_program::{program_option::COption, program_pack::Pack},
        system_program,
    };
    use spl_token::state::Mint;

    use crate::support::constants::{
        LEGACY_TOKEN_PROGRAM, WSOL_BADGE_SENTINEL, WSOL_BADGE_SENTINEL_BUMP, WSOL_DECIMALS,
        WSOL_MINT,
    };

    #[test]
    fn canonical_wsol_profile_accepts_the_exact_absent_badge_sentinel() {
        let mut mint_lamports = 1;
        let mut mint_data = vec![0_u8; Mint::LEN];
        Mint::pack(
            Mint {
                mint_authority: COption::None,
                supply: 0,
                decimals: WSOL_DECIMALS,
                is_initialized: true,
                freeze_authority: COption::None,
            },
            &mut mint_data,
        )
        .unwrap();
        let mint_account = AccountInfo::new(
            &WSOL_MINT,
            false,
            false,
            &mut mint_lamports,
            &mut mint_data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );

        let (derived_badge, bump) = find_meteora_token_badge(&WSOL_MINT);
        assert_eq!(derived_badge, WSOL_BADGE_SENTINEL);
        assert_eq!(bump, WSOL_BADGE_SENTINEL_BUMP);

        let system_owner = system_program::ID;
        let mut badge_lamports = 0;
        let mut badge_data = [];
        let badge_account = AccountInfo::new(
            &WSOL_BADGE_SENTINEL,
            false,
            false,
            &mut badge_lamports,
            &mut badge_data,
            &system_owner,
            false,
        );
        let inspection =
            validate_mint_and_badge(&mint_account, &LEGACY_TOKEN_PROGRAM, &badge_account)
                .expect("canonical legacy WSOL must not require initialized badge data");
        assert_eq!(inspection.token_program, LEGACY_TOKEN_PROGRAM);
        assert_eq!(inspection.decimals, WSOL_DECIMALS);
        assert_eq!(inspection.extension_flags, 0);
        assert!(!inspection.requires_badge);
        assert!(!inspection.has_non_disabled_transfer_hook);
        assert_eq!(
            inspection.profile(),
            alignment_liquidity::features::launch::MintProfile::legacy()
        );
    }
}
