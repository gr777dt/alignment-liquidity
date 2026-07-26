use anchor_lang::{
    prelude::*,
    solana_program::{program_option::COption, program_pack::Pack},
};
use anchor_spl::token::spl_token::state::{
    Account as LegacyTokenAccount, AccountState as LegacyAccountState, Mint as LegacyMint,
};

use crate::core::{
    constants::{LEGACY_TOKEN_PROGRAM, WSOL_DECIMALS, WSOL_MINT},
    errors::AlignmentError,
    mint::MintInspection,
};

pub fn validate_base_mint_not_wsol(base_mint: &Pubkey) -> Result<()> {
    require_keys_neq!(*base_mint, WSOL_MINT, AlignmentError::BaseMintIsWsol);
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeWsolAccountState {
    pub synchronized_amount: u64,
    pub native_reserve: u64,
    pub unsynchronized_lamport_surplus: u64,
}

/// Validates one legacy native-WSOL token account against the runtime rent
/// reserve supplied by the caller.
pub fn validate_native_wsol_account(
    account: &AccountInfo<'_>,
    expected_authority: &Pubkey,
    expected_native_reserve: u64,
) -> Result<NativeWsolAccountState> {
    require!(
        *account.owner == LEGACY_TOKEN_PROGRAM && !account.executable,
        AlignmentError::InvalidWsolNativeAccountState
    );

    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidWsolNativeAccountState))?;
    require_eq!(
        data.len(),
        LegacyTokenAccount::LEN,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let token_account = LegacyTokenAccount::unpack_unchecked(&data)
        .map_err(|_| error!(AlignmentError::InvalidWsolNativeAccountState))?;
    require!(
        token_account.state == LegacyAccountState::Initialized
            && token_account.mint == WSOL_MINT
            && token_account.owner == *expected_authority,
        AlignmentError::InvalidWsolNativeAccountState
    );

    let native_reserve = match token_account.is_native {
        COption::Some(reserve) => reserve,
        COption::None => return err!(AlignmentError::InvalidWsolNativeAccountState),
    };
    require_eq!(
        native_reserve,
        expected_native_reserve,
        AlignmentError::InvalidWsolNativeAccountState
    );
    let synchronized_backing = native_reserve
        .checked_add(token_account.amount)
        .ok_or_else(|| error!(AlignmentError::InvalidWsolNativeAccountState))?;
    let unsynchronized_lamport_surplus = account
        .lamports()
        .checked_sub(synchronized_backing)
        .ok_or_else(|| error!(AlignmentError::InvalidWsolNativeAccountState))?;

    Ok(NativeWsolAccountState {
        synchronized_amount: token_account.amount,
        native_reserve,
        unsynchronized_lamport_surplus,
    })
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

    struct NativeAccountTestCase {
        token_account: LegacyTokenAccount,
        lamports: u64,
        program_owner: Pubkey,
        executable: bool,
        data_len: usize,
    }

    fn assert_anchor_error<T>(result: Result<T>, expected_name: &str) {
        match result {
            Err(anchor_lang::error::Error::AnchorError(error)) => {
                assert_eq!(error.error_name, expected_name);
            }
            Err(error) => panic!("expected Anchor error {expected_name}, got {error:?}"),
            Ok(_) => panic!("expected Anchor error {expected_name}"),
        }
    }

    fn assert_invalid_native_account(result: Result<NativeWsolAccountState>) {
        assert_anchor_error(result, "InvalidWsolNativeAccountState");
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

    fn native_token_account(
        authority: Pubkey,
        amount: u64,
        native_reserve: Option<u64>,
    ) -> LegacyTokenAccount {
        LegacyTokenAccount {
            mint: WSOL_MINT,
            owner: authority,
            amount,
            delegate: COption::None,
            state: LegacyAccountState::Initialized,
            is_native: native_reserve.map_or(COption::None, COption::Some),
            delegated_amount: 0,
            close_authority: COption::None,
        }
    }

    fn validate_native_test_account(
        case: NativeAccountTestCase,
        expected_authority: &Pubkey,
        expected_native_reserve: u64,
    ) -> Result<NativeWsolAccountState> {
        let key = Pubkey::new_unique();
        let mut lamports = case.lamports;
        let mut data = vec![0_u8; LegacyTokenAccount::LEN];
        LegacyTokenAccount::pack(case.token_account, &mut data).unwrap();
        data.resize(case.data_len, 0);
        let account = AccountInfo::new(
            &key,
            false,
            false,
            &mut lamports,
            &mut data,
            &case.program_owner,
            case.executable,
        );
        validate_native_wsol_account(&account, expected_authority, expected_native_reserve)
    }

    fn canonical_native_case(
        authority: Pubkey,
        amount: u64,
        native_reserve: u64,
        lamports: u64,
    ) -> NativeAccountTestCase {
        NativeAccountTestCase {
            token_account: native_token_account(authority, amount, Some(native_reserve)),
            lamports,
            program_owner: LEGACY_TOKEN_PROGRAM,
            executable: false,
            data_len: LegacyTokenAccount::LEN,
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

    #[test]
    fn native_wsol_account_accepts_exact_backing_and_positive_surplus() {
        let authority = Pubkey::new_unique();
        let native_reserve = 2_039_280;
        let synchronized_amount = 10_000;

        let exact = validate_native_test_account(
            canonical_native_case(
                authority,
                synchronized_amount,
                native_reserve,
                native_reserve + synchronized_amount,
            ),
            &authority,
            native_reserve,
        )
        .unwrap();
        assert_eq!(
            exact,
            NativeWsolAccountState {
                synchronized_amount,
                native_reserve,
                unsynchronized_lamport_surplus: 0,
            }
        );

        let surplus = 777;
        let with_surplus = validate_native_test_account(
            canonical_native_case(
                authority,
                synchronized_amount,
                native_reserve,
                native_reserve + synchronized_amount + surplus,
            ),
            &authority,
            native_reserve,
        )
        .unwrap();
        assert_eq!(
            with_surplus,
            NativeWsolAccountState {
                synchronized_amount,
                native_reserve,
                unsynchronized_lamport_surplus: surplus,
            }
        );
    }

    #[test]
    fn native_wsol_account_rejects_invalid_native_state_and_backing() {
        let authority = Pubkey::new_unique();
        let native_reserve = 2_039_280;
        let synchronized_amount = 10_000;

        let encoded_reserve = native_reserve + 1;
        assert_invalid_native_account(validate_native_test_account(
            canonical_native_case(
                authority,
                synchronized_amount,
                encoded_reserve,
                encoded_reserve + synchronized_amount,
            ),
            &authority,
            native_reserve,
        ));

        assert_invalid_native_account(validate_native_test_account(
            canonical_native_case(
                authority,
                synchronized_amount,
                native_reserve,
                native_reserve + synchronized_amount - 1,
            ),
            &authority,
            native_reserve,
        ));

        let mut non_native = canonical_native_case(
            authority,
            synchronized_amount,
            native_reserve,
            native_reserve + synchronized_amount,
        );
        non_native.token_account.is_native = COption::None;
        assert_invalid_native_account(validate_native_test_account(
            non_native,
            &authority,
            native_reserve,
        ));

        assert_invalid_native_account(validate_native_test_account(
            canonical_native_case(authority, 1, u64::MAX, u64::MAX),
            &authority,
            u64::MAX,
        ));
    }

    #[test]
    fn native_wsol_account_rejects_identity_layout_and_state_substitutions() {
        let authority = Pubkey::new_unique();
        let native_reserve = 2_039_280;
        let synchronized_amount = 10_000;
        let lamports = native_reserve + synchronized_amount;

        let mut wrong_program_owner =
            canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
        wrong_program_owner.program_owner = anchor_spl::token_2022::ID;
        assert_invalid_native_account(validate_native_test_account(
            wrong_program_owner,
            &authority,
            native_reserve,
        ));

        let mut executable =
            canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
        executable.executable = true;
        assert_invalid_native_account(validate_native_test_account(
            executable,
            &authority,
            native_reserve,
        ));

        for data_len in [LegacyTokenAccount::LEN - 1, LegacyTokenAccount::LEN + 1] {
            let mut wrong_layout =
                canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
            wrong_layout.data_len = data_len;
            assert_invalid_native_account(validate_native_test_account(
                wrong_layout,
                &authority,
                native_reserve,
            ));
        }

        let mut wrong_mint =
            canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
        wrong_mint.token_account.mint = Pubkey::new_unique();
        assert_invalid_native_account(validate_native_test_account(
            wrong_mint,
            &authority,
            native_reserve,
        ));

        let mut wrong_authority =
            canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
        wrong_authority.token_account.owner = Pubkey::new_unique();
        assert_invalid_native_account(validate_native_test_account(
            wrong_authority,
            &authority,
            native_reserve,
        ));

        for state in [
            LegacyAccountState::Uninitialized,
            LegacyAccountState::Frozen,
        ] {
            let mut wrong_state =
                canonical_native_case(authority, synchronized_amount, native_reserve, lamports);
            wrong_state.token_account.state = state;
            assert_invalid_native_account(validate_native_test_account(
                wrong_state,
                &authority,
                native_reserve,
            ));
        }
    }
}
