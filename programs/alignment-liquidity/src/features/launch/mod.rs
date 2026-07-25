use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::{
    core::{
        errors::AlignmentError,
        seeds::{find_position_nft_mint, CONFIG_SEED, LAUNCH_SEED},
    },
    features::config::{ProtocolConfig, CONFIG_VERSION},
};

pub const LAUNCH_VERSION: u8 = 1;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LaunchStatus {
    #[default]
    Uninitialized,
    Active,
}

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

#[account]
#[derive(Debug, PartialEq, Eq)]
pub struct Launch {
    pub version: u8,
    pub status: LaunchStatus,
    pub config: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub base_decimals: u8,
    pub quote_decimals: u8,
    pub base_mint_profile: MintProfile,
    pub quote_mint_profile: MintProfile,
    pub meteora_pool: Pubkey,
    pub meteora_position: Pubkey,
    pub position_nft_mint: Pubkey,
    pub position_nft_account: Pubkey,
    pub cumulative_base_deposited: u64,
    pub cumulative_quote_deposited: u64,
    pub cumulative_liquidity_locked: u128,
    pub config_bump: u8,
    pub launch_bump: u8,
    pub protocol_authority_bump: u8,
    pub position_nft_mint_bump: u8,
}

impl Launch {
    pub const DATA_LEN: usize = 1 // version
        + 1 // status
        + (32 * 5) // config, mints, token programs
        + 2 // mint decimals
        + (MintProfile::SERIALIZED_LEN * 2)
        + (32 * 4) // Meteora pool, position, NFT mint/account
        + 8 // cumulative base deposited
        + 8 // cumulative quote deposited
        + 16 // cumulative liquidity locked
        + 4; // stored PDA bumps
    pub const SPACE: usize = 8 + Self::DATA_LEN;

    pub fn validate_version(&self) -> Result<()> {
        require_eq!(
            self.version,
            LAUNCH_VERSION,
            AlignmentError::InvalidLaunchVersion
        );
        Ok(())
    }

    pub fn require_uninitialized(&self) -> Result<()> {
        require!(
            self.status == LaunchStatus::Uninitialized,
            AlignmentError::LaunchNotUninitialized
        );
        Ok(())
    }

    pub fn require_active(&self) -> Result<()> {
        require!(
            self.status == LaunchStatus::Active,
            AlignmentError::LaunchNotActive
        );
        Ok(())
    }

    /// Marks a fully verified launch active. CPI handlers should call this
    /// only after all reloads, debit checks, and permanent-lock postconditions.
    pub fn mark_active(&mut self) -> Result<()> {
        self.require_uninitialized()?;
        require!(
            self.base_mint_profile.is_validated()
                && self.quote_mint_profile.is_validated()
                && self.meteora_pool != Pubkey::default()
                && self.meteora_position != Pubkey::default()
                && self.position_nft_mint != Pubkey::default()
                && self.position_nft_account != Pubkey::default()
                && self.cumulative_liquidity_locked > 0,
            AlignmentError::LaunchNotReady
        );
        self.status = LaunchStatus::Active;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeLaunch<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.config_bump,
        has_one = authority @ AlignmentError::Unauthorized,
        constraint = config.version == CONFIG_VERSION
            @ AlignmentError::InvalidConfigVersion,
    )]
    pub config: Account<'info, ProtocolConfig>,
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        constraint = base_mint.key() != quote_mint.key()
            @ AlignmentError::MintsMustDiffer,
        constraint = *base_mint.to_account_info().owner
            == base_token_program.key()
            @ AlignmentError::InvalidBaseTokenProgram,
    )]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        constraint = *quote_mint.to_account_info().owner
            == quote_token_program.key()
            @ AlignmentError::InvalidQuoteTokenProgram,
    )]
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,
    pub base_token_program: Interface<'info, TokenInterface>,
    pub quote_token_program: Interface<'info, TokenInterface>,
    #[account(
        init,
        payer = authority,
        space = Launch::SPACE,
        seeds = [LAUNCH_SEED, base_mint.key().as_ref()],
        bump,
    )]
    pub launch: Account<'info, Launch>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<InitializeLaunch>) -> Result<()> {
    let config_key = ctx.accounts.config.key();
    let base_mint = ctx.accounts.base_mint.key();
    let quote_mint = ctx.accounts.quote_mint.key();
    let base_token_program = ctx.accounts.base_token_program.key();
    let quote_token_program = ctx.accounts.quote_token_program.key();
    let base_decimals = ctx.accounts.base_mint.decimals;
    let quote_decimals = ctx.accounts.quote_mint.decimals;
    let (_, position_nft_mint_bump) =
        find_position_nft_mint(ctx.program_id, &ctx.accounts.launch.key());

    require_keys_neq!(base_mint, quote_mint, AlignmentError::MintsMustDiffer);
    require_keys_eq!(
        *ctx.accounts.base_mint.to_account_info().owner,
        base_token_program,
        AlignmentError::InvalidBaseTokenProgram
    );
    require_keys_eq!(
        *ctx.accounts.quote_mint.to_account_info().owner,
        quote_token_program,
        AlignmentError::InvalidQuoteTokenProgram
    );

    let launch = &mut ctx.accounts.launch;
    launch.version = LAUNCH_VERSION;
    launch.status = LaunchStatus::Uninitialized;
    launch.config = config_key;
    launch.base_mint = base_mint;
    launch.quote_mint = quote_mint;
    launch.base_token_program = base_token_program;
    launch.quote_token_program = quote_token_program;
    launch.base_decimals = base_decimals;
    launch.quote_decimals = quote_decimals;
    launch.base_mint_profile = MintProfile::unvalidated();
    launch.quote_mint_profile = MintProfile::unvalidated();
    launch.meteora_pool = Pubkey::default();
    launch.meteora_position = Pubkey::default();
    launch.position_nft_mint = Pubkey::default();
    launch.position_nft_account = Pubkey::default();
    launch.cumulative_base_deposited = 0;
    launch.cumulative_quote_deposited = 0;
    launch.cumulative_liquidity_locked = 0;
    launch.config_bump = ctx.accounts.config.config_bump;
    launch.launch_bump = ctx.bumps.launch;
    launch.protocol_authority_bump = ctx.accounts.config.protocol_authority_bump;
    launch.position_nft_mint_bump = position_nft_mint_bump;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::AnchorSerialize;

    fn uninitialized_launch() -> Launch {
        Launch {
            version: LAUNCH_VERSION,
            status: LaunchStatus::Uninitialized,
            config: Pubkey::new_unique(),
            base_mint: Pubkey::new_unique(),
            quote_mint: Pubkey::new_unique(),
            base_token_program: Pubkey::new_unique(),
            quote_token_program: Pubkey::new_unique(),
            base_decimals: 9,
            quote_decimals: 6,
            base_mint_profile: MintProfile::unvalidated(),
            quote_mint_profile: MintProfile::unvalidated(),
            meteora_pool: Pubkey::default(),
            meteora_position: Pubkey::default(),
            position_nft_mint: Pubkey::default(),
            position_nft_account: Pubkey::default(),
            cumulative_base_deposited: 0,
            cumulative_quote_deposited: 0,
            cumulative_liquidity_locked: 0,
            config_bump: 1,
            launch_bump: 2,
            protocol_authority_bump: 0,
            position_nft_mint_bump: 0,
        }
    }

    #[test]
    fn launch_layout_matches_allocated_space() {
        let launch = uninitialized_launch();
        let mut serialized = Vec::new();
        AnchorSerialize::serialize(&launch, &mut serialized).unwrap();

        assert_eq!(serialized.len(), Launch::DATA_LEN);
        assert_eq!(Launch::DATA_LEN, 348);
        assert_eq!(Launch::SPACE, 356);
    }

    #[test]
    fn launch_only_transitions_to_active_once() {
        let mut launch = uninitialized_launch();

        assert!(!launch.base_mint_profile.is_validated());
        assert!(launch.require_uninitialized().is_ok());
        assert!(launch.mark_active().is_err());

        launch.base_mint_profile = MintProfile::legacy();
        launch.quote_mint_profile = MintProfile::token_2022(1, false);
        launch.meteora_pool = Pubkey::new_unique();
        launch.meteora_position = Pubkey::new_unique();
        launch.position_nft_mint = Pubkey::new_unique();
        launch.position_nft_account = Pubkey::new_unique();
        launch.cumulative_liquidity_locked = 1;
        assert!(launch.mark_active().is_ok());
        assert_eq!(launch.status, LaunchStatus::Active);
        assert!(launch.require_active().is_ok());
        assert!(launch.mark_active().is_err());
    }
}
