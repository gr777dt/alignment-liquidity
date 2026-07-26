use alignment_liquidity::{accounts, instruction};
use anchor_lang::{InstructionData, ToAccountMetas};
use solana_instruction::Instruction;
use solana_pubkey::Pubkey;

use super::{
    constants::{ALIGNMENT_LIQUIDITY_ID, LEGACY_TOKEN_PROGRAM, WSOL_MINT},
    pda,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InitializeConfigAccounts {
    pub config: Pubkey,
    pub protocol_authority: Pubkey,
    pub bootstrap_authority: Pubkey,
    pub wrapper_program: Pubkey,
    pub wrapper_program_data: Pubkey,
}

impl InitializeConfigAccounts {
    pub fn canonical(bootstrap_authority: Pubkey) -> Self {
        let (config, _) = pda::protocol_config();
        let (protocol_authority, _) = pda::protocol_authority(&config);
        let (wrapper_program_data, _) = pda::wrapper_program_data();
        Self {
            config,
            protocol_authority,
            bootstrap_authority,
            wrapper_program: ALIGNMENT_LIQUIDITY_ID,
            wrapper_program_data,
        }
    }
}

pub fn initialize_config(
    accounts: InitializeConfigAccounts,
    min_authority_reserve_lamports: u64,
    operational_authority: Pubkey,
) -> Instruction {
    Instruction {
        program_id: ALIGNMENT_LIQUIDITY_ID,
        accounts: accounts::InitializeConfig {
            config: accounts.config,
            protocol_authority: accounts.protocol_authority,
            bootstrap_authority: accounts.bootstrap_authority,
            wrapper_program: accounts.wrapper_program,
            wrapper_program_data: accounts.wrapper_program_data,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::InitializeConfig {
            min_authority_reserve_lamports,
            operational_authority,
        }
        .data(),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InitializeLaunchAccounts {
    pub config: Pubkey,
    pub operational_authority: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub base_badge: Pubkey,
    pub launch: Pubkey,
}

impl InitializeLaunchAccounts {
    pub fn canonical(
        operational_authority: Pubkey,
        base_mint: Pubkey,
        base_token_program: Pubkey,
    ) -> Self {
        let (config, _) = pda::protocol_config();
        let (launch, _) = pda::launch(&base_mint);
        let (base_badge, _) = pda::token_badge(&base_mint);
        Self {
            config,
            operational_authority,
            base_mint,
            quote_mint: WSOL_MINT,
            base_token_program,
            quote_token_program: LEGACY_TOKEN_PROGRAM,
            base_badge,
            launch,
        }
    }
}

pub fn initialize_launch(accounts: InitializeLaunchAccounts) -> Instruction {
    Instruction {
        program_id: ALIGNMENT_LIQUIDITY_ID,
        accounts: accounts::InitializeLaunch {
            config: accounts.config,
            operational_authority: accounts.operational_authority,
            base_mint: accounts.base_mint,
            quote_mint: accounts.quote_mint,
            base_token_program: accounts.base_token_program,
            quote_token_program: accounts.quote_token_program,
            base_badge: accounts.base_badge,
            launch: accounts.launch,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::InitializeLaunch {}.data(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::constants::{PROTOCOL_AUTHORITY, PROTOCOL_CONFIG, WRAPPER_PROGRAM_DATA};

    #[test]
    fn config_builder_uses_the_six_audited_accounts_in_order() {
        let bootstrap_authority = Pubkey::new_unique();
        let operational_authority = Pubkey::new_unique();
        let instruction = initialize_config(
            InitializeConfigAccounts::canonical(bootstrap_authority),
            42,
            operational_authority,
        );

        assert_eq!(instruction.program_id, ALIGNMENT_LIQUIDITY_ID);
        assert_eq!(
            instruction
                .accounts
                .iter()
                .map(|meta| meta.pubkey)
                .collect::<Vec<_>>(),
            vec![
                PROTOCOL_CONFIG,
                PROTOCOL_AUTHORITY,
                bootstrap_authority,
                ALIGNMENT_LIQUIDITY_ID,
                WRAPPER_PROGRAM_DATA,
                anchor_lang::system_program::ID,
            ]
        );
        let mutability_and_signers = instruction
            .accounts
            .iter()
            .map(|meta| (meta.is_writable, meta.is_signer))
            .collect::<Vec<_>>();
        assert_eq!(
            mutability_and_signers,
            vec![
                (true, false),
                (false, false),
                (true, true),
                (false, false),
                (false, false),
                (false, false),
            ]
        );
        assert_eq!(
            instruction.data,
            instruction::InitializeConfig {
                min_authority_reserve_lamports: 42,
                operational_authority,
            }
            .data()
        );
    }

    #[test]
    fn launch_builder_places_the_base_badge_after_the_token_programs() {
        let operational_authority = Pubkey::new_unique();
        let base_mint = Pubkey::new_unique();
        let accounts =
            InitializeLaunchAccounts::canonical(operational_authority, base_mint, spl_token::ID);
        let instruction = initialize_launch(accounts);

        assert_eq!(instruction.program_id, ALIGNMENT_LIQUIDITY_ID);
        assert_eq!(
            instruction
                .accounts
                .iter()
                .map(|meta| meta.pubkey)
                .collect::<Vec<_>>(),
            vec![
                PROTOCOL_CONFIG,
                operational_authority,
                base_mint,
                WSOL_MINT,
                spl_token::ID,
                LEGACY_TOKEN_PROGRAM,
                accounts.base_badge,
                accounts.launch,
                anchor_lang::system_program::ID,
            ]
        );
        let mutability_and_signers = instruction
            .accounts
            .iter()
            .map(|meta| (meta.is_writable, meta.is_signer))
            .collect::<Vec<_>>();
        assert_eq!(
            mutability_and_signers,
            vec![
                (false, false),
                (true, true),
                (false, false),
                (false, false),
                (false, false),
                (false, false),
                (false, false),
                (true, false),
                (false, false),
            ]
        );
        assert_eq!(instruction.data, instruction::InitializeLaunch {}.data());
    }
}
