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
        mint::inspect_mint, pda::find_meteora_token_badge, validation::validate_mint_and_badge,
    };
    use anchor_lang::{prelude::AccountInfo, system_program};
    use solana_pubkey::{pubkey, Pubkey};

    const PUMP_MINT: Pubkey = pubkey!("pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn");
    const PUMP_BADGE: Pubkey = pubkey!("J6ZTErt5Lg9wT5P9o7GDnSN9eQnbQ52gAbGqTJmMMey");
    const PUMP_MINT_BYTES: &[u8; 474] = include_bytes!("../../fixtures/pump_mint.bin");

    #[test]
    fn finalized_pump_snapshot_requires_the_absent_canonical_badge() {
        let token_program = spl_token_2022::ID;
        let mut mint_lamports = 8_276_749_021;
        let mut mint_data = PUMP_MINT_BYTES.to_vec();
        let mint_account = AccountInfo::new(
            &PUMP_MINT,
            false,
            false,
            &mut mint_lamports,
            &mut mint_data,
            &token_program,
            false,
        );

        let inspection = inspect_mint(&mint_account, &token_program)
            .expect("the exact finalized PUMP mint bytes must decode");
        assert_eq!(inspection.decimals, 6);
        assert_eq!(inspection.extension_flags, 802_816);
        assert!(inspection.has_non_disabled_transfer_hook);
        assert!(inspection.requires_badge);

        let (derived_badge, bump) = find_meteora_token_badge(&PUMP_MINT);
        assert_eq!(derived_badge, PUMP_BADGE);
        assert_eq!(bump, 255);

        // A missing runtime account is represented as the canonical address
        // with zero lamports, empty data, and System Program ownership.
        let system_owner = system_program::ID;
        let mut badge_lamports = 0;
        let mut badge_data = [];
        let badge_account = AccountInfo::new(
            &PUMP_BADGE,
            false,
            false,
            &mut badge_lamports,
            &mut badge_data,
            &system_owner,
            false,
        );
        let actual = validate_mint_and_badge(&mint_account, &token_program, &badge_account)
            .expect_err("badge-required PUMP must reject an absent canonical badge");
        match actual {
            anchor_lang::error::Error::AnchorError(actual) => {
                assert_eq!(actual.error_name, "MissingTokenBadge");
                assert_eq!(actual.error_code_number, 6020);
                assert_eq!(
                    actual.error_msg,
                    "A required canonical Meteora token badge is missing"
                );
            }
            other => panic!("expected MissingTokenBadge Anchor error, got {other:?}"),
        }
    }
}
