use anchor_lang::prelude::*;

use crate::core::{
    errors::AlignmentError,
    seeds::{CONFIG_SEED, PROTOCOL_AUTHORITY_SEED},
};

pub const CONFIG_VERSION: u8 = 1;

#[account]
#[derive(Debug, PartialEq, Eq)]
pub struct ProtocolConfig {
    pub version: u8,
    pub authority: Pubkey,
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
        payer = authority,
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
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(
    ctx: Context<InitializeConfig>,
    min_authority_reserve_lamports: u64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.version = CONFIG_VERSION;
    config.authority = ctx.accounts.authority.key();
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
            authority: Pubkey::new_unique(),
            min_authority_reserve_lamports: u64::MAX,
            config_bump: u8::MAX,
            protocol_authority_bump: u8::MAX,
        };
        let mut serialized = Vec::new();
        AnchorSerialize::serialize(&config, &mut serialized).unwrap();

        assert_eq!(serialized.len(), ProtocolConfig::DATA_LEN);
        assert_eq!(ProtocolConfig::SPACE, 51);
    }
}
