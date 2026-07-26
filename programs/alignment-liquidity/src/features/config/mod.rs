use anchor_lang::prelude::*;

use crate::core::{
    errors::AlignmentError,
    seeds::{CONFIG_SEED, PROTOCOL_AUTHORITY_SEED},
};

mod bootstrap;

pub const CONFIG_VERSION: u8 = 1;

#[account]
#[derive(Debug, PartialEq, Eq)]
pub struct ProtocolConfig {
    pub version: u8,
    pub operational_authority: Pubkey,
    pub min_authority_reserve_lamports: u64,
    pub config_bump: u8,
    pub protocol_authority_bump: u8,
}

impl ProtocolConfig {
    pub const DATA_LEN: usize = 1 + 32 + 8 + 1 + 1;
    pub const SPACE: usize = 8 + Self::DATA_LEN;

    pub fn validate_version(&self) -> Result<()> {
        require_eq!(
            self.version,
            CONFIG_VERSION,
            AlignmentError::InvalidConfigVersion
        );
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(
        init,
        payer = bootstrap_authority,
        space = ProtocolConfig::SPACE,
        seeds = [CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, ProtocolConfig>,
    /// CHECK: This is a signer PDA, not a serialized state account. Its
    /// canonical address, owner, data length, and executable flag are all
    /// constrained here.
    #[account(
        seeds = [
            PROTOCOL_AUTHORITY_SEED,
            config.key().as_ref(),
        ],
        bump,
        constraint = protocol_authority.to_account_info().owner
            == &System::id()
            @ AlignmentError::InvalidProtocolAuthorityOwner,
        constraint = protocol_authority.to_account_info().data_is_empty()
            @ AlignmentError::ProtocolAuthorityHasData,
        constraint = !protocol_authority.to_account_info().executable
            @ AlignmentError::ProtocolAuthorityExecutable,
    )]
    pub protocol_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub bootstrap_authority: Signer<'info>,
    /// CHECK: The wrapper executable is validated against this program's ID,
    /// the upgradeable loader, and its serialized Program state.
    #[account(
        address = crate::ID @ AlignmentError::InvalidWrapperProgram,
        constraint = wrapper_program.to_account_info().executable
            @ AlignmentError::InvalidWrapperProgram,
    )]
    pub wrapper_program: UncheckedAccount<'info>,
    /// CHECK: The canonical linked ProgramData account, loader state, and
    /// current upgrade authority are validated explicitly.
    pub wrapper_program_data: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(
    ctx: Context<InitializeConfig>,
    min_authority_reserve_lamports: u64,
    operational_authority: Pubkey,
) -> Result<()> {
    let wrapper_program = ctx.accounts.wrapper_program.to_account_info();
    let wrapper_program_data = ctx.accounts.wrapper_program_data.to_account_info();
    bootstrap::validate_secure_bootstrap(
        &wrapper_program,
        &wrapper_program_data,
        &ctx.accounts.bootstrap_authority.key(),
    )?;
    bootstrap::validate_operational_authority(&operational_authority)?;

    let config = &mut ctx.accounts.config;
    config.version = CONFIG_VERSION;
    config.operational_authority = operational_authority;
    config.min_authority_reserve_lamports = min_authority_reserve_lamports;
    config.config_bump = ctx.bumps.config;
    config.protocol_authority_bump = ctx.bumps.protocol_authority;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::AnchorSerialize;

    #[test]
    fn config_layout_matches_allocated_space() {
        let config = ProtocolConfig {
            version: CONFIG_VERSION,
            operational_authority: Pubkey::new_unique(),
            min_authority_reserve_lamports: u64::MAX,
            config_bump: u8::MAX,
            protocol_authority_bump: u8::MAX,
        };
        let mut serialized = Vec::new();
        AnchorSerialize::serialize(&config, &mut serialized).unwrap();

        assert_eq!(serialized.len(), ProtocolConfig::DATA_LEN);
        assert_eq!(ProtocolConfig::SPACE, 51);
    }

    #[test]
    fn config_serializes_explicit_operational_authority_in_the_frozen_layout() {
        let operational_authority = Pubkey::new_unique();
        let config = ProtocolConfig {
            version: CONFIG_VERSION,
            operational_authority,
            min_authority_reserve_lamports: 42,
            config_bump: 7,
            protocol_authority_bump: 9,
        };
        let mut serialized = Vec::new();
        AnchorSerialize::serialize(&config, &mut serialized).unwrap();

        assert_eq!(config.operational_authority, operational_authority);
        assert_eq!(&serialized[1..33], operational_authority.as_ref());
        assert_eq!(serialized.len(), ProtocolConfig::DATA_LEN);
        assert_eq!(ProtocolConfig::SPACE, 51);
    }
}
