use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::{
    extension::StateWithExtensions, state::Account as SplTokenAccount,
};

use crate::core::{errors::AlignmentError, wsol::NativeWsolAccountState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundingSnapshot {
    pub authority_lamports: u64,
    pub base_source_amount: u64,
    pub quote_source_amount: u64,
    pub quote_source_unsynchronized_lamport_surplus: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActualDebits {
    pub authority_lamports: u64,
    pub base_amount: u64,
    pub quote_amount: u64,
}

pub fn token_account_amount(account: &AccountInfo<'_>) -> Result<u64> {
    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidSourceState))?;
    let state = StateWithExtensions::<SplTokenAccount>::unpack(&data)
        .map_err(|_| error!(AlignmentError::InvalidSourceState))?;
    Ok(state.base.amount)
}

pub fn capture_funding_snapshot(
    authority: &AccountInfo<'_>,
    base_source: &AccountInfo<'_>,
    quote_source: NativeWsolAccountState,
) -> Result<FundingSnapshot> {
    Ok(FundingSnapshot {
        authority_lamports: authority.lamports(),
        base_source_amount: token_account_amount(base_source)?,
        quote_source_amount: quote_source.synchronized_amount,
        quote_source_unsynchronized_lamport_surplus: quote_source.unsynchronized_lamport_surplus,
    })
}

pub fn calculate_actual_debits(
    before: FundingSnapshot,
    after: FundingSnapshot,
) -> Result<ActualDebits> {
    require_eq!(
        before.quote_source_unsynchronized_lamport_surplus,
        after.quote_source_unsynchronized_lamport_surplus,
        AlignmentError::InvalidWsolNativeAccountState
    );

    Ok(ActualDebits {
        authority_lamports: before
            .authority_lamports
            .checked_sub(after.authority_lamports)
            .ok_or_else(|| error!(AlignmentError::BalanceDebitUnderflow))?,
        base_amount: before
            .base_source_amount
            .checked_sub(after.base_source_amount)
            .ok_or_else(|| error!(AlignmentError::BalanceDebitUnderflow))?,
        quote_amount: before
            .quote_source_amount
            .checked_sub(after.quote_source_amount)
            .ok_or_else(|| error!(AlignmentError::BalanceDebitUnderflow))?,
    })
}

pub fn enforce_initial_debit_limits(
    debits: ActualDebits,
    max_base_debit: u64,
    max_quote_debit: u64,
    max_rent_debit_lamports: u64,
    authority_lamports_after: u64,
    minimum_authority_reserve_lamports: u64,
) -> Result<()> {
    enforce_token_debit_limits(debits, max_base_debit, max_quote_debit)?;
    require!(
        debits.authority_lamports <= max_rent_debit_lamports,
        AlignmentError::RentDebitExceeded
    );
    require!(
        authority_lamports_after >= minimum_authority_reserve_lamports,
        AlignmentError::AuthorityReserveViolated
    );
    Ok(())
}

pub fn enforce_token_debit_limits(
    debits: ActualDebits,
    max_base_debit: u64,
    max_quote_debit: u64,
) -> Result<()> {
    require!(
        debits.base_amount <= max_base_debit,
        AlignmentError::BaseDebitExceeded
    );
    require!(
        debits.quote_amount <= max_quote_debit,
        AlignmentError::QuoteDebitExceeded
    );
    Ok(())
}

pub fn require_available_source_balances(
    snapshot: FundingSnapshot,
    required_base_amount: u64,
    required_quote_amount: u64,
) -> Result<()> {
    require!(
        snapshot.base_source_amount >= required_base_amount,
        AlignmentError::BaseDebitExceeded
    );
    require!(
        snapshot.quote_source_amount >= required_quote_amount,
        AlignmentError::QuoteDebitExceeded
    );
    Ok(())
}

pub fn checked_add_deposits(
    cumulative_base: u64,
    cumulative_quote: u64,
    debits: ActualDebits,
) -> Result<(u64, u64)> {
    let base = cumulative_base
        .checked_add(debits.base_amount)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    let quote = cumulative_quote
        .checked_add(debits.quote_amount)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    Ok((base, quote))
}

pub fn checked_add_locked_liquidity(
    cumulative_locked: u128,
    liquidity_delta: u128,
) -> Result<u128> {
    cumulative_locked
        .checked_add(liquidity_delta)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::{program_option::COption, program_pack::Pack};
    use anchor_spl::token_2022::spl_token_2022::state::AccountState;

    #[test]
    fn funding_snapshot_uses_validated_native_wsol_state() {
        let authority_key = Pubkey::new_unique();
        let base_mint = Pubkey::new_unique();
        let base_source_key = Pubkey::new_unique();
        let system_owner = system_program::ID;
        let token_program = anchor_spl::token::ID;
        let mut authority_lamports = 100;
        let mut authority_data = [];
        let authority = AccountInfo::new(
            &authority_key,
            false,
            false,
            &mut authority_lamports,
            &mut authority_data,
            &system_owner,
            false,
        );

        let mut base_source_lamports = 1;
        let mut base_source_data = vec![0_u8; SplTokenAccount::LEN];
        SplTokenAccount::pack(
            SplTokenAccount {
                mint: base_mint,
                owner: authority_key,
                amount: 80,
                delegate: COption::None,
                state: AccountState::Initialized,
                is_native: COption::None,
                delegated_amount: 0,
                close_authority: COption::None,
            },
            &mut base_source_data,
        )
        .unwrap();
        let base_source = AccountInfo::new(
            &base_source_key,
            false,
            false,
            &mut base_source_lamports,
            &mut base_source_data,
            &token_program,
            false,
        );
        let quote_source = NativeWsolAccountState {
            synchronized_amount: 60,
            native_reserve: 2_039_280,
            unsynchronized_lamport_surplus: 17,
        };

        assert_eq!(
            capture_funding_snapshot(&authority, &base_source, quote_source).unwrap(),
            FundingSnapshot {
                authority_lamports: 100,
                base_source_amount: 80,
                quote_source_amount: 60,
                quote_source_unsynchronized_lamport_surplus: 17,
            }
        );
    }

    #[test]
    fn debits_are_checked_and_directional() {
        let before = FundingSnapshot {
            authority_lamports: 100,
            base_source_amount: 80,
            quote_source_amount: 60,
            quote_source_unsynchronized_lamport_surplus: 0,
        };
        let after = FundingSnapshot {
            authority_lamports: 70,
            base_source_amount: 50,
            quote_source_amount: 40,
            quote_source_unsynchronized_lamport_surplus: 0,
        };
        assert_eq!(
            calculate_actual_debits(before, after).unwrap(),
            ActualDebits {
                authority_lamports: 30,
                base_amount: 30,
                quote_amount: 20,
            }
        );

        let increased = FundingSnapshot {
            base_source_amount: 81,
            ..after
        };
        assert!(calculate_actual_debits(before, increased).is_err());
    }

    #[test]
    fn equal_positive_quote_lamport_surplus_is_accepted() {
        let before = FundingSnapshot {
            authority_lamports: 100,
            base_source_amount: 80,
            quote_source_amount: 60,
            quote_source_unsynchronized_lamport_surplus: 17,
        };
        let after = FundingSnapshot {
            authority_lamports: 70,
            base_source_amount: 50,
            quote_source_amount: 40,
            quote_source_unsynchronized_lamport_surplus: 17,
        };

        assert_eq!(
            calculate_actual_debits(before, after).unwrap(),
            ActualDebits {
                authority_lamports: 30,
                base_amount: 30,
                quote_amount: 20,
            }
        );
    }

    #[test]
    fn quote_lamport_surplus_must_be_preserved() {
        let before = FundingSnapshot {
            authority_lamports: 100,
            base_source_amount: 80,
            quote_source_amount: 60,
            quote_source_unsynchronized_lamport_surplus: 17,
        };
        let after = FundingSnapshot {
            authority_lamports: 70,
            base_source_amount: 50,
            quote_source_amount: 40,
            quote_source_unsynchronized_lamport_surplus: 18,
        };

        match calculate_actual_debits(before, after) {
            Err(anchor_lang::error::Error::AnchorError(error)) => {
                assert_eq!(error.error_name, "InvalidWsolNativeAccountState");
            }
            result => panic!("expected InvalidWsolNativeAccountState, got {result:?}"),
        }
    }

    #[test]
    fn cumulative_accounting_cannot_wrap() {
        let debits = ActualDebits {
            authority_lamports: 0,
            base_amount: 1,
            quote_amount: 1,
        };
        assert!(checked_add_deposits(u64::MAX, 0, debits).is_err());
        assert!(checked_add_locked_liquidity(u128::MAX, 1).is_err());
    }
}
