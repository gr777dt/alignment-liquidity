use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::{
    extension::{self, BaseStateWithExtensions, ExtensionType, StateWithExtensions},
    state::Mint,
};

use crate::core::errors::AlignmentError;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenProgramKind {
    /// Mint ownership is known, but the frozen extension/badge rules have not
    /// yet been applied.
    #[default]
    Unvalidated,
    /// Legacy SPL Token mint; no Token-2022 extensions exist.
    Legacy,
    /// Token-2022 mint.
    Token2022,
}

/// A deterministic record of the mint checks performed before pool creation.
///
/// `extension_flags` uses one bit per Token-2022 `ExtensionType` discriminant.
/// It is zero for legacy mints. `requires_badge` records whether validation
/// used the canonical Meteora badge path.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MintProfile {
    pub token_program_kind: TokenProgramKind,
    pub extension_flags: u64,
    pub requires_badge: bool,
}

impl MintProfile {
    pub const SERIALIZED_LEN: usize = 1 + 8 + 1;

    pub const fn unvalidated() -> Self {
        Self {
            token_program_kind: TokenProgramKind::Unvalidated,
            extension_flags: 0,
            requires_badge: false,
        }
    }

    pub const fn legacy() -> Self {
        Self {
            token_program_kind: TokenProgramKind::Legacy,
            extension_flags: 0,
            requires_badge: false,
        }
    }

    pub const fn token_2022(extension_flags: u64, requires_badge: bool) -> Self {
        Self {
            token_program_kind: TokenProgramKind::Token2022,
            extension_flags,
            requires_badge,
        }
    }

    pub const fn is_validated(self) -> bool {
        !matches!(self.token_program_kind, TokenProgramKind::Unvalidated)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MintInspection {
    pub token_program: Pubkey,
    pub decimals: u8,
    pub extension_flags: u64,
    pub requires_badge: bool,
    pub has_non_disabled_transfer_hook: bool,
}

impl MintInspection {
    pub fn profile(self) -> MintProfile {
        if self.token_program == anchor_spl::token::ID {
            MintProfile::legacy()
        } else {
            MintProfile::token_2022(self.extension_flags, self.requires_badge)
        }
    }
}

fn extension_flag(extension: ExtensionType) -> Result<u64> {
    let discriminant = u16::from(extension);
    1u64.checked_shl(u32::from(discriminant))
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))
}

fn is_permissionless_extension(extension: ExtensionType) -> bool {
    matches!(
        extension,
        ExtensionType::TransferFeeConfig
            | ExtensionType::MetadataPointer
            | ExtensionType::TokenMetadata
    )
}

/// Applies the exact mint rules from the pinned
/// `programs/cp-amm/src/utils/token.rs`.
///
/// Badge accounts are deliberately not read here. The returned
/// `requires_badge` bit tells the caller whether the canonical badge must be
/// validated before the profile can be accepted.
pub fn inspect_mint(
    mint_account: &AccountInfo<'_>,
    supplied_token_program: &Pubkey,
) -> Result<MintInspection> {
    require!(
        *supplied_token_program == anchor_spl::token::ID
            || *supplied_token_program == anchor_spl::token_2022::ID,
        AlignmentError::InvalidTokenProgram
    );
    require!(
        *mint_account.owner == anchor_spl::token::ID
            || *mint_account.owner == anchor_spl::token_2022::ID,
        AlignmentError::InvalidMintOwner
    );
    require_keys_eq!(
        *mint_account.owner,
        *supplied_token_program,
        AlignmentError::InvalidMintOwner
    );

    let mint_data = mint_account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidMintData))?;
    let mint = StateWithExtensions::<Mint>::unpack(&mint_data)
        .map_err(|_| error!(AlignmentError::InvalidMintData))?;
    require!(mint.base.is_initialized, AlignmentError::InvalidMintData);

    if *supplied_token_program == anchor_spl::token::ID {
        return Ok(MintInspection {
            token_program: *supplied_token_program,
            decimals: mint.base.decimals,
            extension_flags: 0,
            requires_badge: false,
            has_non_disabled_transfer_hook: false,
        });
    }

    require!(
        !anchor_spl::token_2022::spl_token_2022::native_mint::check_id(mint_account.key),
        AlignmentError::NativeMintUnsupported
    );

    let extensions = mint
        .get_extension_types()
        .map_err(|_| error!(AlignmentError::InvalidMintData))?;
    let mut extension_flags = 0u64;
    let mut requires_badge = false;
    let mut has_non_disabled_transfer_hook = false;

    for extension_type in extensions {
        extension_flags = extension_flags
            .checked_add(extension_flag(extension_type)?)
            .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;

        if is_permissionless_extension(extension_type) {
            continue;
        }

        if extension_type == ExtensionType::TransferHook {
            let transfer_hook = mint
                .get_extension::<extension::transfer_hook::TransferHook>()
                .map_err(|_| error!(AlignmentError::InvalidMintData))?;
            let program_id = Option::<Pubkey>::from(transfer_hook.program_id);
            let authority = Option::<Pubkey>::from(transfer_hook.authority);
            if program_id.is_none() && authority.is_none() {
                continue;
            }
            has_non_disabled_transfer_hook = true;
        }

        requires_badge = true;
    }

    Ok(MintInspection {
        token_program: *supplied_token_program,
        decimals: mint.base.decimals,
        extension_flags,
        requires_badge,
        has_non_disabled_transfer_hook,
    })
}

pub fn validate_stored_mint_profile(
    inspection: MintInspection,
    stored_decimals: u8,
    stored_profile: MintProfile,
) -> Result<()> {
    require_eq!(
        inspection.decimals,
        stored_decimals,
        AlignmentError::MintDecimalsChanged
    );
    require!(
        inspection.profile() == stored_profile,
        AlignmentError::MintProfileChanged
    );
    Ok(())
}

pub fn validate_profile_program(profile: MintProfile, token_program: &Pubkey) -> Result<()> {
    let expected_kind = if *token_program == anchor_spl::token::ID {
        TokenProgramKind::Legacy
    } else if *token_program == anchor_spl::token_2022::ID {
        TokenProgramKind::Token2022
    } else {
        return err!(AlignmentError::InvalidTokenProgram);
    };
    require!(
        profile.token_program_kind == expected_kind,
        AlignmentError::MintProfileChanged
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::program_option::COption;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        transfer_hook::TransferHook, BaseStateWithExtensionsMut, StateWithExtensionsMut,
    };

    #[test]
    fn only_the_pinned_permissionless_extensions_are_accepted() {
        assert!(is_permissionless_extension(
            ExtensionType::TransferFeeConfig
        ));
        assert!(is_permissionless_extension(ExtensionType::MetadataPointer));
        assert!(is_permissionless_extension(ExtensionType::TokenMetadata));
        assert!(!is_permissionless_extension(
            ExtensionType::MintCloseAuthority
        ));
        assert!(!is_permissionless_extension(
            ExtensionType::PermanentDelegate
        ));
    }

    #[test]
    fn extension_flags_are_discriminant_stable() {
        assert_eq!(
            extension_flag(ExtensionType::TransferFeeConfig).unwrap(),
            1 << u16::from(ExtensionType::TransferFeeConfig)
        );
        assert_ne!(
            extension_flag(ExtensionType::MetadataPointer).unwrap(),
            extension_flag(ExtensionType::TokenMetadata).unwrap()
        );
    }

    #[test]
    fn transfer_hook_profile_requires_badge_only_when_configured() {
        let authority = Pubkey::new_unique();
        let program_id = Pubkey::new_unique();
        let cases = [
            (None, None, false),
            (Some(authority), None, true),
            (None, Some(program_id), true),
            (Some(authority), Some(program_id), true),
        ];
        let expected_flag = extension_flag(ExtensionType::TransferHook).unwrap();

        for (hook_authority, hook_program_id, requires_badge) in cases {
            let mint_len =
                ExtensionType::try_calculate_account_len::<Mint>(&[ExtensionType::TransferHook])
                    .unwrap();
            let mut mint_data = vec![0_u8; mint_len];
            {
                let mut mint =
                    StateWithExtensionsMut::<Mint>::unpack_uninitialized(&mut mint_data).unwrap();
                let transfer_hook = mint.init_extension::<TransferHook>(true).unwrap();
                transfer_hook.authority = hook_authority.try_into().unwrap();
                transfer_hook.program_id = hook_program_id.try_into().unwrap();
                mint.base = Mint {
                    mint_authority: COption::None,
                    supply: 0,
                    decimals: 6,
                    is_initialized: true,
                    freeze_authority: COption::None,
                };
                mint.pack_base();
                mint.init_account_type().unwrap();
            }

            let mint_key = Pubkey::new_unique();
            let mut mint_lamports = 1;
            let mint_account = AccountInfo::new(
                &mint_key,
                false,
                false,
                &mut mint_lamports,
                &mut mint_data,
                &anchor_spl::token_2022::ID,
                false,
            );
            let inspection = inspect_mint(&mint_account, &anchor_spl::token_2022::ID).unwrap();

            assert_eq!(inspection.decimals, 6);
            assert_eq!(inspection.extension_flags, expected_flag);
            assert_eq!(inspection.requires_badge, requires_badge);
            assert_eq!(inspection.has_non_disabled_transfer_hook, requires_badge);
            assert_eq!(
                inspection.profile(),
                MintProfile::token_2022(expected_flag, requires_badge)
            );
        }
    }
}
