use anchor_lang::{
    prelude::*,
    solana_program::bpf_loader_upgradeable::{self, UpgradeableLoaderState},
    AccountDeserialize,
};

use crate::core::errors::AlignmentError;

/// Validates that Config is being initialized by the wrapper program's current
/// upgrade authority.
pub(super) fn validate_secure_bootstrap(
    wrapper_program: &AccountInfo<'_>,
    wrapper_program_data: &AccountInfo<'_>,
    bootstrap_authority: &Pubkey,
) -> Result<()> {
    require_keys_eq!(
        *wrapper_program.key,
        crate::ID,
        AlignmentError::InvalidWrapperProgram
    );
    require!(
        wrapper_program.executable,
        AlignmentError::InvalidWrapperProgram
    );
    require_keys_eq!(
        *wrapper_program.owner,
        bpf_loader_upgradeable::ID,
        AlignmentError::InvalidWrapperProgramOwner
    );

    let linked_program_data = match deserialize_wrapper_program(wrapper_program)? {
        UpgradeableLoaderState::Program {
            programdata_address,
        } => programdata_address,
        _ => return err!(AlignmentError::InvalidWrapperProgramState),
    };
    let canonical_program_data =
        bpf_loader_upgradeable::get_program_data_address(wrapper_program.key);
    require_keys_eq!(
        linked_program_data,
        canonical_program_data,
        AlignmentError::InvalidWrapperProgramData
    );
    require_keys_eq!(
        *wrapper_program_data.key,
        canonical_program_data,
        AlignmentError::InvalidWrapperProgramData
    );
    require_keys_eq!(
        *wrapper_program_data.owner,
        bpf_loader_upgradeable::ID,
        AlignmentError::InvalidProgramDataOwner
    );
    require!(
        !wrapper_program_data.executable,
        AlignmentError::InvalidProgramDataState
    );

    let upgrade_authority = match deserialize_program_data(wrapper_program_data)? {
        UpgradeableLoaderState::ProgramData {
            upgrade_authority_address,
            ..
        } => upgrade_authority_address
            .ok_or_else(|| error!(AlignmentError::ImmutableWrapperProgram))?,
        _ => return err!(AlignmentError::InvalidProgramDataState),
    };
    require_keys_eq!(
        upgrade_authority,
        *bootstrap_authority,
        AlignmentError::InvalidBootstrapAuthority
    );
    Ok(())
}

pub(super) fn validate_operational_authority(operational_authority: &Pubkey) -> Result<()> {
    require_keys_neq!(
        *operational_authority,
        Pubkey::default(),
        AlignmentError::InvalidOperationalAuthority
    );
    Ok(())
}

fn deserialize_wrapper_program(account: &AccountInfo<'_>) -> Result<UpgradeableLoaderState> {
    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidWrapperProgramState))?;
    let mut input: &[u8] = data.as_ref();
    UpgradeableLoaderState::try_deserialize_unchecked(&mut input)
        .map_err(|_| error!(AlignmentError::InvalidWrapperProgramState))
}

fn deserialize_program_data(account: &AccountInfo<'_>) -> Result<UpgradeableLoaderState> {
    let data = account
        .try_borrow_data()
        .map_err(|_| error!(AlignmentError::InvalidProgramDataState))?;
    let mut input: &[u8] = data.as_ref();
    UpgradeableLoaderState::try_deserialize_unchecked(&mut input)
        .map_err(|_| error!(AlignmentError::InvalidProgramDataState))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::Error;

    fn program_state(program_data: &Pubkey) -> Vec<u8> {
        let mut data = Vec::with_capacity(UpgradeableLoaderState::size_of_program());
        data.extend_from_slice(&2_u32.to_le_bytes());
        data.extend_from_slice(program_data.as_ref());
        data
    }

    fn program_data_state(upgrade_authority: Option<&Pubkey>) -> Vec<u8> {
        let mut data = Vec::with_capacity(UpgradeableLoaderState::size_of_programdata_metadata());
        data.extend_from_slice(&3_u32.to_le_bytes());
        data.extend_from_slice(&0_u64.to_le_bytes());
        match upgrade_authority {
            Some(authority) => {
                data.push(1);
                data.extend_from_slice(authority.as_ref());
            }
            None => data.push(0),
        }
        data.resize(UpgradeableLoaderState::size_of_programdata_metadata(), 0);
        data
    }

    #[allow(clippy::too_many_arguments)]
    fn validate_fixture(
        program_key: Pubkey,
        program_owner: Pubkey,
        program_executable: bool,
        mut program_bytes: Vec<u8>,
        program_data_key: Pubkey,
        program_data_owner: Pubkey,
        program_data_executable: bool,
        mut program_data_bytes: Vec<u8>,
        bootstrap_authority: Pubkey,
    ) -> Result<()> {
        let mut program_lamports = 1;
        let mut program_data_lamports = 1;
        let program = AccountInfo::new(
            &program_key,
            false,
            false,
            &mut program_lamports,
            &mut program_bytes,
            &program_owner,
            program_executable,
        );
        let program_data = AccountInfo::new(
            &program_data_key,
            false,
            false,
            &mut program_data_lamports,
            &mut program_data_bytes,
            &program_data_owner,
            program_data_executable,
        );
        validate_secure_bootstrap(&program, &program_data, &bootstrap_authority)
    }

    fn assert_error_name(result: Result<()>, expected: &str) {
        match result.expect_err("validation must fail") {
            Error::AnchorError(error) => assert_eq!(error.error_name, expected),
            error => panic!("expected Anchor error {expected}, received {error:?}"),
        }
    }

    #[test]
    fn current_upgrade_authority_authorizes_bootstrap() {
        let program_key = crate::ID;
        let program_data_key = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let bootstrap_authority = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert!(validate_fixture(
            program_key,
            loader,
            true,
            program_state(&program_data_key),
            program_data_key,
            loader,
            false,
            program_data_state(Some(&bootstrap_authority)),
            bootstrap_authority,
        )
        .is_ok());
    }

    #[test]
    fn unrelated_bootstrap_signer_is_rejected() {
        let program_key = crate::ID;
        let program_data_key = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let upgrade_authority = Pubkey::new_unique();
        let unrelated_signer = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                program_data_state(Some(&upgrade_authority)),
                unrelated_signer,
            ),
            "InvalidBootstrapAuthority",
        );
    }

    #[test]
    fn wrapper_program_identity_owner_executable_and_state_are_enforced() {
        let program_key = crate::ID;
        let program_data_key = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let bootstrap_authority = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert_error_name(
            validate_fixture(
                Pubkey::new_unique(),
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidWrapperProgram",
        );
        assert_error_name(
            validate_fixture(
                program_key,
                System::id(),
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidWrapperProgramOwner",
        );
        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                false,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidWrapperProgram",
        );
        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                0_u32.to_le_bytes().to_vec(),
                program_data_key,
                loader,
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidWrapperProgramState",
        );
    }

    #[test]
    fn program_data_for_another_program_is_rejected() {
        let program_key = crate::ID;
        let canonical_program_data = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let other_program = Pubkey::new_unique();
        let other_program_data = bpf_loader_upgradeable::get_program_data_address(&other_program);
        let bootstrap_authority = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&canonical_program_data),
                other_program_data,
                loader,
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidWrapperProgramData",
        );
    }

    #[test]
    fn program_data_owner_executable_and_state_are_enforced() {
        let program_key = crate::ID;
        let program_data_key = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let bootstrap_authority = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                System::id(),
                false,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidProgramDataOwner",
        );
        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                true,
                program_data_state(Some(&bootstrap_authority)),
                bootstrap_authority,
            ),
            "InvalidProgramDataState",
        );
        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                0_u32.to_le_bytes().to_vec(),
                bootstrap_authority,
            ),
            "InvalidProgramDataState",
        );
    }

    #[test]
    fn immutable_program_is_rejected() {
        let program_key = crate::ID;
        let program_data_key = bpf_loader_upgradeable::get_program_data_address(&program_key);
        let bootstrap_authority = Pubkey::new_unique();
        let loader = bpf_loader_upgradeable::ID;

        assert_error_name(
            validate_fixture(
                program_key,
                loader,
                true,
                program_state(&program_data_key),
                program_data_key,
                loader,
                false,
                program_data_state(None),
                bootstrap_authority,
            ),
            "ImmutableWrapperProgram",
        );
    }

    #[test]
    fn default_operational_authority_is_rejected() {
        assert_error_name(
            validate_operational_authority(&Pubkey::default()),
            "InvalidOperationalAuthority",
        );
        assert!(validate_operational_authority(&Pubkey::new_unique()).is_ok());
    }
}
