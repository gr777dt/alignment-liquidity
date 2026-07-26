use anchor_lang::{prelude::*, solana_program::program_option::COption, Discriminator, Space};
use anchor_spl::{
    associated_token::get_associated_token_address_with_program_id,
    token_2022::spl_token_2022::{
        extension::{self, BaseStateWithExtensions, ExtensionType, StateWithExtensions},
        state::{Account as SplTokenAccount, AccountState, Mint},
    },
    token_2022_extensions::spl_token_metadata_interface::state::TokenMetadata,
};

use crate::core::{
    constants::{LEGACY_TOKEN_PROGRAM, WSOL_MINT},
    errors::AlignmentError,
    wsol::{validate_native_wsol_account, NativeWsolAccountState},
};

use super::pda;

pub use super::mint::{revalidate_mint_and_badge, validate_mint_and_badge, validate_token_badge};

fn unpack_token_account(account: &AccountInfo<'_>) -> Result<SplTokenAccount> {
    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidSourceState))?;
    let state = StateWithExtensions::<SplTokenAccount>::unpack(&data)
        .map_err(|_| error!(AlignmentError::InvalidSourceState))?;
    Ok(state.base)
}

pub fn validate_meteora_program(meteora_program: &AccountInfo<'_>) -> Result<()> {
    require!(
        meteora_program.key() == cp_amm::ID && meteora_program.executable,
        AlignmentError::InvalidMeteoraProgram
    );
    Ok(())
}

pub fn validate_protocol_authority(
    authority: &AccountInfo<'_>,
    config: &Pubkey,
    stored_bump: u8,
) -> Result<()> {
    pda::validate_wrapper_protocol_authority(authority.key, config, stored_bump)?;
    require_keys_eq!(
        *authority.owner,
        system_program::ID,
        AlignmentError::InvalidProtocolAuthorityOwner
    );
    require_eq!(
        authority.data_len(),
        0,
        AlignmentError::ProtocolAuthorityHasData
    );
    require!(
        !authority.executable,
        AlignmentError::ProtocolAuthorityExecutable
    );
    Ok(())
}

pub fn validate_authority_funding(
    authority_lamports: u64,
    max_rent_debit_lamports: u64,
    minimum_reserve_lamports: u64,
) -> Result<()> {
    let required = max_rent_debit_lamports
        .checked_add(minimum_reserve_lamports)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    require!(
        authority_lamports >= required,
        AlignmentError::InsufficientAuthorityLamports
    );
    Ok(())
}

pub fn validate_authority_reserve(
    authority_lamports: u64,
    minimum_reserve_lamports: u64,
) -> Result<()> {
    require!(
        authority_lamports >= minimum_reserve_lamports,
        AlignmentError::AuthorityReserveViolated
    );
    Ok(())
}

pub fn validate_canonical_base_source_account(
    source_account: &AccountInfo<'_>,
    protocol_authority: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> Result<u64> {
    require_keys_neq!(*mint, WSOL_MINT, AlignmentError::BaseMintIsWsol);
    let expected =
        get_associated_token_address_with_program_id(protocol_authority, mint, token_program);
    require_keys_eq!(
        source_account.key(),
        expected,
        AlignmentError::InvalidBaseSourceAccount
    );
    require_keys_eq!(
        *source_account.owner,
        *token_program,
        AlignmentError::InvalidSourceTokenProgram
    );

    let source = unpack_token_account(source_account)?;
    require_keys_eq!(source.mint, *mint, AlignmentError::InvalidSourceMint);
    require_keys_eq!(
        source.owner,
        *protocol_authority,
        AlignmentError::InvalidSourceAuthority
    );
    require!(
        source.state == AccountState::Initialized,
        AlignmentError::InvalidSourceState
    );
    Ok(source.amount)
}

pub fn validate_canonical_wsol_source_account(
    source_account: &AccountInfo<'_>,
    protocol_authority: &Pubkey,
    expected_native_reserve: u64,
) -> Result<NativeWsolAccountState> {
    let expected = get_associated_token_address_with_program_id(
        protocol_authority,
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    );
    require_keys_eq!(
        source_account.key(),
        expected,
        AlignmentError::InvalidWsolSourceAccount
    );
    require_keys_eq!(
        *source_account.owner,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidSourceTokenProgram
    );
    validate_native_wsol_account(source_account, protocol_authority, expected_native_reserve)
}

pub fn validate_wsol_vault(
    vault_account: &AccountInfo<'_>,
    pool: &Pubkey,
    expected_native_reserve: u64,
) -> Result<NativeWsolAccountState> {
    pda::validate_wsol_vault_address(vault_account.key, pool)?;
    require_keys_eq!(
        *vault_account.owner,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolVault
    );
    let vault = unpack_token_account(vault_account)
        .map_err(|_| error!(AlignmentError::InvalidWsolVault))?;
    require!(
        vault.mint == WSOL_MINT
            && vault.owner == pda::find_meteora_pool_authority().0
            && vault.state == AccountState::Initialized,
        AlignmentError::InvalidWsolVault
    );
    validate_native_wsol_account(
        vault_account,
        &pda::find_meteora_pool_authority().0,
        expected_native_reserve,
    )
}

pub fn validate_base_vault(
    vault_account: &AccountInfo<'_>,
    mint: &Pubkey,
    token_program: &Pubkey,
    pool: &Pubkey,
) -> Result<u64> {
    require_keys_neq!(*mint, WSOL_MINT, AlignmentError::BaseMintIsWsol);
    pda::validate_token_vault_address(vault_account.key, mint, pool)?;
    require_keys_eq!(
        *vault_account.owner,
        *token_program,
        AlignmentError::InvalidMeteoraVault
    );
    let vault = unpack_token_account(vault_account)
        .map_err(|_| error!(AlignmentError::InvalidMeteoraVault))?;
    require!(
        vault.mint == *mint
            && vault.owner == pda::find_meteora_pool_authority().0
            && vault.state == AccountState::Initialized,
        AlignmentError::InvalidMeteoraVault
    );
    Ok(vault.amount)
}

pub fn validate_position_nft_account(
    nft_account: &AccountInfo<'_>,
    position_nft_mint: &Pubkey,
    protocol_authority: &Pubkey,
) -> Result<()> {
    pda::validate_position_nft_account_address(nft_account.key, position_nft_mint)?;
    require_keys_eq!(
        *nft_account.owner,
        anchor_spl::token_2022::ID,
        AlignmentError::InvalidPositionNftAccount
    );
    let nft = unpack_token_account(nft_account)
        .map_err(|_| error!(AlignmentError::InvalidPositionNftAccount))?;
    require_keys_eq!(
        nft.mint,
        *position_nft_mint,
        AlignmentError::InvalidPositionNftAccount
    );
    require_keys_eq!(
        nft.owner,
        *protocol_authority,
        AlignmentError::InvalidPositionNftOwner
    );
    require!(
        nft.state == AccountState::Initialized && nft.amount == 1,
        AlignmentError::InvalidPositionNftAccount
    );
    Ok(())
}

pub fn validate_position_nft_mint(
    mint_account: &AccountInfo<'_>,
    launch: &Pubkey,
    stored_bump: u8,
    pool: &Pubkey,
) -> Result<()> {
    pda::validate_wrapper_position_nft_mint(mint_account.key, launch, stored_bump)?;
    require_keys_eq!(
        *mint_account.owner,
        anchor_spl::token_2022::ID,
        AlignmentError::InvalidPositionNftMint
    );
    let data = mint_account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    let mint = StateWithExtensions::<Mint>::unpack(&data)
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    let pool_authority = pda::find_meteora_pool_authority().0;
    require!(
        mint.base.is_initialized
            && mint.base.decimals == 0
            && mint.base.supply == 1
            && mint.base.mint_authority == COption::Some(pool_authority)
            && mint.base.freeze_authority == COption::Some(*pool),
        AlignmentError::InvalidPositionNftMint
    );

    let extensions = mint
        .get_extension_types()
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    require!(
        extensions.len() == 3
            && extensions.contains(&ExtensionType::MintCloseAuthority)
            && extensions.contains(&ExtensionType::MetadataPointer)
            && extensions.contains(&ExtensionType::TokenMetadata),
        AlignmentError::InvalidPositionNftMint
    );

    let close_authority = mint
        .get_extension::<extension::mint_close_authority::MintCloseAuthority>()
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    require!(
        Option::<Pubkey>::from(close_authority.close_authority) == Some(pool_authority),
        AlignmentError::InvalidPositionNftMint
    );
    let metadata_pointer = mint
        .get_extension::<extension::metadata_pointer::MetadataPointer>()
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    require!(
        Option::<Pubkey>::from(metadata_pointer.authority) == Some(pool_authority)
            && Option::<Pubkey>::from(metadata_pointer.metadata_address)
                == Some(mint_account.key()),
        AlignmentError::InvalidPositionNftMint
    );
    let metadata = mint
        .get_variable_len_extension::<TokenMetadata>()
        .map_err(|_| error!(AlignmentError::InvalidPositionNftMint))?;
    require!(
        Option::<Pubkey>::from(metadata.update_authority) == Some(pool_authority)
            && metadata.mint == mint_account.key()
            && metadata.name == "Meteora Position NFT"
            && metadata.symbol == "MPN"
            && metadata.uri
                == "https://raw.githubusercontent.com/MeteoraAg/token-metadata/main/meteora_position_nft.png"
            && metadata.additional_metadata.is_empty(),
        AlignmentError::InvalidPositionNftMint
    );
    Ok(())
}

pub fn validate_uninitialized_pool_account(
    pool_account: &AccountInfo<'_>,
    base_mint: &Pubkey,
    quote_mint: &Pubkey,
) -> Result<()> {
    pda::validate_pool_address(pool_account.key, base_mint, quote_mint)?;
    if *pool_account.owner == cp_amm::ID {
        msg!(
            "canonical Meteora pool already initialized: {}",
            pool_account.key()
        );
        return err!(AlignmentError::MeteoraPoolAlreadyInitialized);
    }
    validate_creation_account(pool_account, AlignmentError::InvalidMeteoraPool)
}

/// Accepts a canonical future downstream account with any lamport balance
/// while it remains an unallocated, non-executable System account.
pub fn validate_creation_account(
    account: &AccountInfo<'_>,
    invalid_error: AlignmentError,
) -> Result<()> {
    if !account.data_is_empty() || *account.owner != system_program::ID || account.executable {
        return Err(invalid_error.into());
    }
    Ok(())
}

pub fn validate_initialized_pool_account(
    pool_account: &AccountInfo<'_>,
    base_mint: &Pubkey,
    quote_mint: &Pubkey,
) -> Result<()> {
    pda::validate_pool_address(pool_account.key, base_mint, quote_mint)?;
    require!(
        meteora_state_account_is_valid::<cp_amm::state::Pool>(pool_account)?,
        AlignmentError::InvalidMeteoraPool
    );
    Ok(())
}

pub fn validate_initialized_position_account(
    position_account: &AccountInfo<'_>,
    position_nft_mint: &Pubkey,
) -> Result<()> {
    pda::validate_position_address(position_account.key, position_nft_mint)?;
    require!(
        meteora_state_account_is_valid::<cp_amm::state::Position>(position_account)?,
        AlignmentError::InvalidMeteoraPosition
    );
    Ok(())
}

fn meteora_state_account_is_valid<T: Discriminator + Space>(
    account: &AccountInfo<'_>,
) -> Result<bool> {
    if *account.owner != cp_amm::ID {
        return Ok(false);
    }
    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::AccountReloadFailed))?;
    Ok(data.len() == T::DISCRIMINATOR.len() + T::INIT_SPACE && data.starts_with(T::DISCRIMINATOR))
}

pub fn validate_position_state(
    position: &cp_amm::state::Position,
    pool: &Pubkey,
    position_nft_mint: &Pubkey,
) -> Result<()> {
    require_keys_eq!(position.pool, *pool, AlignmentError::InvalidPositionPool);
    require_keys_eq!(
        position.nft_mint,
        *position_nft_mint,
        AlignmentError::InvalidPositionNftMint
    );
    Ok(())
}

pub fn validate_initial_permanent_lock(
    position: &cp_amm::state::Position,
    expected_locked: u128,
) -> Result<()> {
    require_eq!(
        position.unlocked_liquidity,
        0,
        AlignmentError::UnlockedLiquidityRemains
    );
    require_eq!(
        position.vested_liquidity,
        0,
        AlignmentError::PermanentLockMismatch
    );
    require_eq!(
        position.permanent_locked_liquidity,
        expected_locked,
        AlignmentError::PermanentLockMismatch
    );
    Ok(())
}

pub fn validate_add_lock_transition(
    position: &cp_amm::state::Position,
    permanently_locked_before: u128,
    liquidity_delta: u128,
) -> Result<u128> {
    require_eq!(
        position.unlocked_liquidity,
        0,
        AlignmentError::UnlockedLiquidityRemains
    );
    let expected = permanently_locked_before
        .checked_add(liquidity_delta)
        .ok_or_else(|| error!(AlignmentError::ArithmeticOverflow))?;
    require_eq!(
        position.permanent_locked_liquidity,
        expected,
        AlignmentError::PermanentLockMismatch
    );
    Ok(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::Error;
    use anchor_lang::solana_program::program_pack::Pack;
    use anchor_spl::token::spl_token::state::{
        Account as LegacyTokenAccount, AccountState as LegacyAccountState,
    };

    fn test_account_info<'a>(
        key: &'a Pubkey,
        lamports: &'a mut u64,
        data: &'a mut [u8],
        owner: &'a Pubkey,
        executable: bool,
    ) -> AccountInfo<'a> {
        AccountInfo::new(key, false, false, lamports, data, owner, executable)
    }

    fn token_badge_data(mint: &Pubkey) -> Vec<u8> {
        let discriminator = <cp_amm::state::TokenBadge as Discriminator>::DISCRIMINATOR;
        let mut data = vec![0_u8; discriminator.len() + cp_amm::state::TokenBadge::INIT_SPACE];
        data[..discriminator.len()].copy_from_slice(discriminator);
        data[discriminator.len()..discriminator.len() + 32].copy_from_slice(mint.as_ref());
        data
    }

    fn native_wsol_account_data(authority: Pubkey, amount: u64, reserve: u64) -> Vec<u8> {
        let token_account = LegacyTokenAccount {
            mint: WSOL_MINT,
            owner: authority,
            amount,
            delegate: COption::None,
            state: LegacyAccountState::Initialized,
            is_native: COption::Some(reserve),
            delegated_amount: 0,
            close_authority: COption::None,
        };
        let mut data = vec![0_u8; LegacyTokenAccount::LEN];
        LegacyTokenAccount::pack(token_account, &mut data).unwrap();
        data
    }

    fn assert_anchor_error(result: Result<()>, expected_name: &str) {
        match result.expect_err("validation must fail") {
            Error::AnchorError(error) => assert_eq!(error.error_name, expected_name),
            error => panic!("expected Anchor error {expected_name}, received {error:?}"),
        }
    }

    #[test]
    fn creation_accounts_accept_zero_or_positive_lamports_only_with_valid_shape() {
        let key = Pubkey::new_unique();
        let system_owner = system_program::ID;
        let wrong_owner = cp_amm::ID;

        for mut lamports in [0_u64, 1, u64::MAX] {
            let mut empty_data = [];
            let account =
                test_account_info(&key, &mut lamports, &mut empty_data, &system_owner, false);
            assert!(
                validate_creation_account(&account, AlignmentError::InvalidMeteoraPosition).is_ok()
            );
        }

        let mut lamports = 1;
        let mut empty_data = [];
        let account = test_account_info(&key, &mut lamports, &mut empty_data, &wrong_owner, false);
        assert_anchor_error(
            validate_creation_account(&account, AlignmentError::InvalidMeteoraPosition),
            "InvalidMeteoraPosition",
        );

        let mut lamports = 1;
        let mut populated_data = [1_u8];
        let account = test_account_info(
            &key,
            &mut lamports,
            &mut populated_data,
            &system_owner,
            false,
        );
        assert_anchor_error(
            validate_creation_account(&account, AlignmentError::InvalidMeteoraPosition),
            "InvalidMeteoraPosition",
        );

        let mut lamports = 1;
        let mut empty_data = [];
        let account = test_account_info(&key, &mut lamports, &mut empty_data, &system_owner, true);
        assert_anchor_error(
            validate_creation_account(&account, AlignmentError::InvalidMeteoraPosition),
            "InvalidMeteoraPosition",
        );
    }

    #[test]
    fn canonical_wsol_source_and_vault_return_native_account_state() {
        let native_reserve = 2_039_280;
        let synchronized_amount = 20_000_000;
        let unsynchronized_lamport_surplus = 777_777;
        let protocol_authority = Pubkey::new_unique();
        let source_key = get_associated_token_address_with_program_id(
            &protocol_authority,
            &WSOL_MINT,
            &LEGACY_TOKEN_PROGRAM,
        );
        let mut source_lamports =
            native_reserve + synchronized_amount + unsynchronized_lamport_surplus;
        let mut source_data =
            native_wsol_account_data(protocol_authority, synchronized_amount, native_reserve);
        let source = test_account_info(
            &source_key,
            &mut source_lamports,
            &mut source_data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );

        let source_state =
            validate_canonical_wsol_source_account(&source, &protocol_authority, native_reserve)
                .unwrap();
        assert_eq!(source_state.synchronized_amount, synchronized_amount);
        assert_eq!(source_state.native_reserve, native_reserve);
        assert_eq!(
            source_state.unsynchronized_lamport_surplus,
            unsynchronized_lamport_surplus
        );

        let pool = Pubkey::new_unique();
        let vault_key = pda::find_meteora_token_vault(&WSOL_MINT, &pool).0;
        let pool_authority = pda::find_meteora_pool_authority().0;
        let mut vault_lamports =
            native_reserve + synchronized_amount + unsynchronized_lamport_surplus;
        let mut vault_data =
            native_wsol_account_data(pool_authority, synchronized_amount, native_reserve);
        let vault = test_account_info(
            &vault_key,
            &mut vault_lamports,
            &mut vault_data,
            &LEGACY_TOKEN_PROGRAM,
            false,
        );

        let vault_state = validate_wsol_vault(&vault, &pool, native_reserve).unwrap();
        assert_eq!(vault_state.synchronized_amount, synchronized_amount);
        assert_eq!(vault_state.native_reserve, native_reserve);
        assert_eq!(
            vault_state.unsynchronized_lamport_surplus,
            unsynchronized_lamport_surplus
        );
    }

    #[test]
    fn base_only_source_and_vault_helpers_reject_wsol() {
        let key = Pubkey::new_unique();
        let owner = system_program::ID;
        let protocol_authority = Pubkey::new_unique();
        let pool = Pubkey::new_unique();
        let mut lamports = 0;
        let mut data = [];
        let account = test_account_info(&key, &mut lamports, &mut data, &owner, false);

        assert_anchor_error(
            validate_canonical_base_source_account(
                &account,
                &protocol_authority,
                &WSOL_MINT,
                &LEGACY_TOKEN_PROGRAM,
            )
            .map(|_| ()),
            "BaseMintIsWsol",
        );
        assert_anchor_error(
            validate_base_vault(&account, &WSOL_MINT, &LEGACY_TOKEN_PROGRAM, &pool).map(|_| ()),
            "BaseMintIsWsol",
        );
    }

    #[test]
    fn initialized_pool_owner_keeps_the_specific_collision_result() {
        let base_mint = Pubkey::new_unique();
        let quote_mint = Pubkey::new_unique();
        let pool_key = pda::find_customizable_pool(&base_mint, &quote_mint).0;
        let mut lamports = 1;
        let mut empty_data = [];
        let account = test_account_info(
            &pool_key,
            &mut lamports,
            &mut empty_data,
            &cp_amm::ID,
            false,
        );

        assert_anchor_error(
            validate_uninitialized_pool_account(&account, &base_mint, &quote_mint),
            "MeteoraPoolAlreadyInitialized",
        );
    }

    #[test]
    fn authority_funding_uses_checked_reserve_math() {
        assert!(validate_authority_funding(20, 8, 12).is_ok());
        assert!(validate_authority_funding(19, 8, 12).is_err());
        assert!(validate_authority_funding(u64::MAX, u64::MAX, 1).is_err());
    }

    #[test]
    fn protocol_authority_rejects_owner_data_and_executable_spoofs() {
        let config = Pubkey::new_unique();
        let (key, bump) = pda::find_wrapper_protocol_authority(&config);
        let system_owner = system_program::ID;
        let wrong_owner = cp_amm::ID;

        let mut lamports = 1;
        let mut empty_data = [];
        let valid = test_account_info(&key, &mut lamports, &mut empty_data, &system_owner, false);
        assert!(validate_protocol_authority(&valid, &config, bump).is_ok());

        let mut lamports = 1;
        let mut empty_data = [];
        let wrong_owner_account =
            test_account_info(&key, &mut lamports, &mut empty_data, &wrong_owner, false);
        assert!(validate_protocol_authority(&wrong_owner_account, &config, bump).is_err());

        let mut lamports = 1;
        let mut populated_data = [1_u8];
        let populated = test_account_info(
            &key,
            &mut lamports,
            &mut populated_data,
            &system_owner,
            false,
        );
        assert!(validate_protocol_authority(&populated, &config, bump).is_err());

        let mut lamports = 1;
        let mut empty_data = [];
        let executable =
            test_account_info(&key, &mut lamports, &mut empty_data, &system_owner, true);
        assert!(validate_protocol_authority(&executable, &config, bump).is_err());
    }

    #[test]
    fn token_badge_rejects_missing_mismatched_and_spoofed_accounts() {
        let mint = Pubkey::new_unique();
        let other_mint = Pubkey::new_unique();
        let (badge_key, _) = pda::find_meteora_token_badge(&mint);
        let cp_owner = cp_amm::ID;
        let system_owner = system_program::ID;

        let mut lamports = 1;
        let mut valid_data = token_badge_data(&mint);
        let valid = test_account_info(&badge_key, &mut lamports, &mut valid_data, &cp_owner, false);
        assert!(validate_token_badge(&valid, &mint).is_ok());

        let mut no_lamports = 0;
        let mut empty_data = [];
        let missing = test_account_info(
            &badge_key,
            &mut no_lamports,
            &mut empty_data,
            &system_owner,
            false,
        );
        assert!(validate_token_badge(&missing, &mint).is_err());

        let mut lamports = 1;
        let mut mismatched_data = token_badge_data(&other_mint);
        let mismatched = test_account_info(
            &badge_key,
            &mut lamports,
            &mut mismatched_data,
            &cp_owner,
            false,
        );
        assert!(validate_token_badge(&mismatched, &mint).is_err());

        let mut lamports = 1;
        let mut spoofed_data = token_badge_data(&mint);
        spoofed_data[0] ^= 0xff;
        let spoofed = test_account_info(
            &badge_key,
            &mut lamports,
            &mut spoofed_data,
            &cp_owner,
            false,
        );
        assert!(validate_token_badge(&spoofed, &mint).is_err());

        let mut lamports = 1;
        let mut valid_data = token_badge_data(&mint);
        let wrong_owner = test_account_info(
            &badge_key,
            &mut lamports,
            &mut valid_data,
            &system_owner,
            false,
        );
        assert!(validate_token_badge(&wrong_owner, &mint).is_err());

        let mut lamports = 1;
        let mut wrong_length_data = token_badge_data(&mint);
        wrong_length_data.pop();
        let wrong_length = test_account_info(
            &badge_key,
            &mut lamports,
            &mut wrong_length_data,
            &cp_owner,
            false,
        );
        assert_anchor_error(
            validate_token_badge(&wrong_length, &mint),
            "InvalidTokenBadgeData",
        );

        let mut lamports = 1;
        let mut oversized_data = token_badge_data(&mint);
        oversized_data.push(0);
        let oversized = test_account_info(
            &badge_key,
            &mut lamports,
            &mut oversized_data,
            &cp_owner,
            false,
        );
        assert_anchor_error(
            validate_token_badge(&oversized, &mint),
            "InvalidTokenBadgeData",
        );

        let mut lamports = 1;
        let mut nonzero_padding_data = token_badge_data(&mint);
        *nonzero_padding_data
            .last_mut()
            .expect("token badge has reserved padding") = 1;
        let nonzero_padding = test_account_info(
            &badge_key,
            &mut lamports,
            &mut nonzero_padding_data,
            &cp_owner,
            false,
        );
        assert_anchor_error(
            validate_token_badge(&nonzero_padding, &mint),
            "InvalidTokenBadgeData",
        );
    }
}
