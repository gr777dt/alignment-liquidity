use anchor_lang::{prelude::*, Discriminator, Space};

use crate::core::{errors::AlignmentError, mint::MintProfile};

use super::pda;

pub use crate::core::mint::{
    inspect_mint, validate_profile_program, validate_stored_mint_profile, MintInspection,
};

/// Validates and captures a mint profile together with its exact canonical
/// Meteora badge boundary. Permissionless mints still supply the canonical
/// address, while badge-required profiles validate the complete badge data.
pub fn validate_mint_and_badge(
    mint_account: &AccountInfo<'_>,
    token_program: &Pubkey,
    badge_account: &AccountInfo<'_>,
) -> Result<MintInspection> {
    pda::validate_token_badge_address(badge_account.key, mint_account.key)?;
    let inspection = inspect_mint(mint_account, token_program)?;
    if inspection.requires_badge {
        validate_token_badge(badge_account, mint_account.key)?;
    }
    Ok(inspection)
}

pub fn revalidate_mint_and_badge(
    mint_account: &AccountInfo<'_>,
    token_program: &Pubkey,
    badge_account: &AccountInfo<'_>,
    stored_decimals: u8,
    stored_profile: MintProfile,
) -> Result<MintInspection> {
    let inspection = validate_mint_and_badge(mint_account, token_program, badge_account)?;
    validate_stored_mint_profile(inspection, stored_decimals, stored_profile)?;
    Ok(inspection)
}

pub fn validate_token_badge(badge_account: &AccountInfo<'_>, mint: &Pubkey) -> Result<()> {
    pda::validate_token_badge_address(badge_account.key, mint)?;

    if badge_account.lamports() == 0 || badge_account.data_is_empty() {
        return err!(AlignmentError::MissingTokenBadge);
    }
    require_keys_eq!(
        *badge_account.owner,
        cp_amm::ID,
        AlignmentError::InvalidTokenBadgeOwner
    );

    let data = badge_account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidTokenBadgeData))?;
    let discriminator = <cp_amm::state::TokenBadge as Discriminator>::DISCRIMINATOR;
    let expected_len = discriminator.len() + cp_amm::state::TokenBadge::INIT_SPACE;
    require_eq!(
        data.len(),
        expected_len,
        AlignmentError::InvalidTokenBadgeData
    );
    require!(
        data.starts_with(discriminator),
        AlignmentError::InvalidTokenBadgeData
    );

    let mint_start = discriminator.len();
    let mint_end = mint_start
        .checked_add(32)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    let stored_mint = Pubkey::try_from(&data[mint_start..mint_end])
        .map_err(|_| error!(AlignmentError::InvalidTokenBadgeData))?;
    require_keys_eq!(stored_mint, *mint, AlignmentError::InvalidTokenBadgeMint);
    require!(
        data[mint_end..].iter().all(|byte| *byte == 0),
        AlignmentError::InvalidTokenBadgeData
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::{program_option::COption, program_pack::Pack};
    use anchor_spl::token::spl_token::state::Mint as LegacyMint;

    #[test]
    fn registration_captures_legacy_profile_through_canonical_base_badge_address() {
        let mint_key = Pubkey::new_unique();
        let mut mint_lamports = 1;
        let mut mint_data = vec![0_u8; LegacyMint::LEN];
        LegacyMint::pack(
            LegacyMint {
                mint_authority: COption::None,
                supply: 0,
                decimals: 6,
                is_initialized: true,
                freeze_authority: COption::None,
            },
            &mut mint_data,
        )
        .unwrap();
        let mint_account = AccountInfo::new(
            &mint_key,
            false,
            false,
            &mut mint_lamports,
            &mut mint_data,
            &anchor_spl::token::ID,
            false,
        );

        let (badge_key, _) = pda::find_meteora_token_badge(&mint_key);
        let mut badge_lamports = 0;
        let mut badge_data = [];
        let badge_account = AccountInfo::new(
            &badge_key,
            false,
            false,
            &mut badge_lamports,
            &mut badge_data,
            &system_program::ID,
            false,
        );

        let inspection =
            validate_mint_and_badge(&mint_account, &anchor_spl::token::ID, &badge_account).unwrap();
        assert_eq!(inspection.decimals, 6);
        assert_eq!(inspection.profile(), MintProfile::legacy());
    }
}
