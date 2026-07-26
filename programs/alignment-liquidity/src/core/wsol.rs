use anchor_lang::{
    prelude::*,
    solana_program::{program_option::COption, program_pack::Pack},
};
use anchor_spl::token::spl_token::state::Mint as LegacyMint;

use crate::core::{
    constants::{LEGACY_TOKEN_PROGRAM, WSOL_DECIMALS, WSOL_MINT},
    errors::AlignmentError,
    mint::MintInspection,
};

pub fn validate_base_mint_not_wsol(base_mint: &Pubkey) -> Result<()> {
    require_keys_neq!(*base_mint, WSOL_MINT, AlignmentError::BaseMintIsWsol);
    Ok(())
}

fn validate_canonical_wsol_state(mint: &LegacyMint) -> Result<()> {
    require_eq!(
        mint.decimals,
        WSOL_DECIMALS,
        AlignmentError::InvalidWsolDecimals
    );
    require!(
        mint.is_initialized
            && mint.supply == 0
            && mint.mint_authority == COption::None
            && mint.freeze_authority == COption::None,
        AlignmentError::InvalidWsolMint
    );
    Ok(())
}

/// Validates the complete frozen account profile of canonical wrapped SOL.
pub fn validate_canonical_wsol_mint(
    mint_account: &AccountInfo<'_>,
    supplied_token_program: &Pubkey,
) -> Result<MintInspection> {
    require_keys_eq!(
        mint_account.key(),
        WSOL_MINT,
        AlignmentError::InvalidWsolMint
    );
    require_keys_eq!(
        *supplied_token_program,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolTokenProgram
    );
    require_keys_eq!(
        *mint_account.owner,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolTokenProgram
    );
    require!(!mint_account.executable, AlignmentError::InvalidWsolMint);

    let data = mint_account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidWsolMint))?;
    require_eq!(data.len(), LegacyMint::LEN, AlignmentError::InvalidWsolMint);
    let mint =
        LegacyMint::unpack_unchecked(&data).map_err(|_| error!(AlignmentError::InvalidWsolMint))?;
    validate_canonical_wsol_state(&mint)?;

    Ok(MintInspection {
        token_program: LEGACY_TOKEN_PROGRAM,
        decimals: WSOL_DECIMALS,
        extension_flags: 0,
        requires_badge: false,
        has_non_disabled_transfer_hook: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_anchor_error<T>(result: Result<T>, expected_name: &str) {
        match result {
            Err(anchor_lang::error::Error::AnchorError(error)) => {
                assert_eq!(error.error_name, expected_name);
            }
            Err(error) => panic!("expected Anchor error {expected_name}, got {error:?}"),
            Ok(_) => panic!("expected Anchor error {expected_name}"),
        }
    }

    fn canonical_state() -> LegacyMint {
        LegacyMint {
            mint_authority: COption::None,
            supply: 0,
            decimals: WSOL_DECIMALS,
            is_initialized: true,
            freeze_authority: COption::None,
        }
    }

    #[test]
    fn canonical_wsol_state_is_exact() {
        assert!(validate_canonical_wsol_state(&canonical_state()).is_ok());

        let mut wrong_decimals = canonical_state();
        wrong_decimals.decimals = WSOL_DECIMALS - 1;
        assert_anchor_error(
            validate_canonical_wsol_state(&wrong_decimals),
            "InvalidWsolDecimals",
        );

        let mut supply = canonical_state();
        supply.supply = 1;
        assert_anchor_error(validate_canonical_wsol_state(&supply), "InvalidWsolMint");

        let mut mint_authority = canonical_state();
        mint_authority.mint_authority = COption::Some(Pubkey::new_unique());
        assert!(validate_canonical_wsol_state(&mint_authority).is_err());

        let mut freeze_authority = canonical_state();
        freeze_authority.freeze_authority = COption::Some(Pubkey::new_unique());
        assert!(validate_canonical_wsol_state(&freeze_authority).is_err());

        let mut uninitialized = canonical_state();
        uninitialized.is_initialized = false;
        assert_anchor_error(
            validate_canonical_wsol_state(&uninitialized),
            "InvalidWsolMint",
        );

        assert_anchor_error(validate_base_mint_not_wsol(&WSOL_MINT), "BaseMintIsWsol");
    }

    #[test]
    fn canonical_wsol_account_and_profile_are_exact() {
        let mut lamports = 1;
        let mut data = vec![0_u8; LegacyMint::LEN];
        LegacyMint::pack(canonical_state(), &mut data).unwrap();
        let account = AccountInfo::new(
            &WSOL_MINT,
            false,
            false,
            &mut lamports,
            &mut data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );

        let inspection = validate_canonical_wsol_mint(&account, &LEGACY_TOKEN_PROGRAM).unwrap();
        assert_eq!(inspection.decimals, WSOL_DECIMALS);
        assert_eq!(
            inspection.profile(),
            crate::core::mint::MintProfile::legacy()
        );
    }

    #[test]
    fn canonical_wsol_account_rejects_identity_program_and_layout_substitutions() {
        let wrong_key = Pubkey::new_unique();
        let wrong_owner = anchor_spl::token_2022::ID;

        let mut lamports = 1;
        let mut data = vec![0_u8; LegacyMint::LEN];
        LegacyMint::pack(canonical_state(), &mut data).unwrap();
        let account = AccountInfo::new(
            &wrong_key,
            false,
            false,
            &mut lamports,
            &mut data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );
        assert_anchor_error(
            validate_canonical_wsol_mint(&account, &LEGACY_TOKEN_PROGRAM),
            "InvalidWsolMint",
        );

        let mut lamports = 1;
        let mut data = vec![0_u8; LegacyMint::LEN];
        LegacyMint::pack(canonical_state(), &mut data).unwrap();
        let account = AccountInfo::new(
            &WSOL_MINT,
            false,
            false,
            &mut lamports,
            &mut data,
            &wrong_owner,
            false,
        );
        assert_anchor_error(
            validate_canonical_wsol_mint(&account, &LEGACY_TOKEN_PROGRAM),
            "InvalidWsolTokenProgram",
        );

        let mut lamports = 1;
        let mut data = vec![0_u8; LegacyMint::LEN];
        LegacyMint::pack(canonical_state(), &mut data).unwrap();
        let account = AccountInfo::new(
            &WSOL_MINT,
            false,
            false,
            &mut lamports,
            &mut data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );
        assert_anchor_error(
            validate_canonical_wsol_mint(&account, &anchor_spl::token_2022::ID),
            "InvalidWsolTokenProgram",
        );

        let mut lamports = 1;
        let mut short_data = vec![0_u8; LegacyMint::LEN - 1];
        let account = AccountInfo::new(
            &WSOL_MINT,
            false,
            false,
            &mut lamports,
            &mut short_data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );
        assert_anchor_error(
            validate_canonical_wsol_mint(&account, &LEGACY_TOKEN_PROGRAM),
            "InvalidWsolMint",
        );
    }
}
