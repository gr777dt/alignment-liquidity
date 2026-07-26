use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::{
    core::{
        constants::{LEGACY_TOKEN_PROGRAM, WSOL_DECIMALS, WSOL_MINT},
        errors::AlignmentError,
        seeds::{find_position_nft_mint, CONFIG_SEED, LAUNCH_SEED},
        wsol::{validate_base_mint_not_wsol, validate_canonical_wsol_mint},
    },
    features::{
        config::{ProtocolConfig, CONFIG_VERSION},
        meteora::mint::validate_mint_and_badge,
    },
};

pub use crate::core::mint::{MintProfile, TokenProgramKind};

pub const LAUNCH_VERSION: u8 = 1;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LaunchStatus {
    #[default]
    Uninitialized,
    Active,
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

    pub fn validate_registered_identity(&self) -> Result<()> {
        validate_base_mint_not_wsol(&self.base_mint)?;
        require_keys_eq!(self.quote_mint, WSOL_MINT, AlignmentError::InvalidWsolMint);
        require_keys_eq!(
            self.quote_token_program,
            LEGACY_TOKEN_PROGRAM,
            AlignmentError::InvalidWsolTokenProgram
        );
        require_eq!(
            self.quote_decimals,
            WSOL_DECIMALS,
            AlignmentError::InvalidWsolDecimals
        );
        require!(
            self.quote_mint_profile == MintProfile::legacy(),
            AlignmentError::InvalidWsolMint
        );
        Ok(())
    }

    /// Marks a fully verified launch active. CPI handlers should call this
    /// only after all reloads, debit checks, and permanent-lock postconditions.
    pub fn mark_active(&mut self) -> Result<()> {
        self.require_uninitialized()?;
        self.validate_registered_identity()?;
        require!(
            self.base_mint_profile.is_validated()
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
        constraint = config.operational_authority == operational_authority.key()
            @ AlignmentError::Unauthorized,
        constraint = config.version == CONFIG_VERSION
            @ AlignmentError::InvalidConfigVersion,
    )]
    pub config: Account<'info, ProtocolConfig>,
    #[account(mut)]
    pub operational_authority: Signer<'info>,
    #[account(
        constraint = base_mint.key() != WSOL_MINT
            @ AlignmentError::BaseMintIsWsol,
        constraint = *base_mint.to_account_info().owner
            == base_token_program.key()
            @ AlignmentError::InvalidBaseTokenProgram,
    )]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        address = WSOL_MINT @ AlignmentError::InvalidWsolMint,
        constraint = *quote_mint.to_account_info().owner
            == LEGACY_TOKEN_PROGRAM
            @ AlignmentError::InvalidWsolTokenProgram,
        constraint = quote_mint.decimals == WSOL_DECIMALS
            @ AlignmentError::InvalidWsolDecimals,
    )]
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,
    pub base_token_program: Interface<'info, TokenInterface>,
    #[account(
        address = LEGACY_TOKEN_PROGRAM @ AlignmentError::InvalidWsolTokenProgram,
    )]
    pub quote_token_program: Interface<'info, TokenInterface>,
    /// CHECK: The handler validates the canonical Meteora TokenBadge address,
    /// owner, discriminator, embedded base mint, and padding when required by
    /// the captured base profile.
    pub base_badge: UncheckedAccount<'info>,
    #[account(
        init,
        payer = operational_authority,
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
    let (_, position_nft_mint_bump) =
        find_position_nft_mint(ctx.program_id, &ctx.accounts.launch.key());

    validate_base_mint_not_wsol(&base_mint)?;
    require_keys_eq!(quote_mint, WSOL_MINT, AlignmentError::InvalidWsolMint);
    require_keys_eq!(
        *ctx.accounts.base_mint.to_account_info().owner,
        base_token_program,
        AlignmentError::InvalidBaseTokenProgram
    );
    require_keys_eq!(
        quote_token_program,
        LEGACY_TOKEN_PROGRAM,
        AlignmentError::InvalidWsolTokenProgram
    );
    let base_inspection = validate_mint_and_badge(
        &ctx.accounts.base_mint.to_account_info(),
        &base_token_program,
        &ctx.accounts.base_badge,
    )?;
    let quote_inspection = validate_canonical_wsol_mint(
        &ctx.accounts.quote_mint.to_account_info(),
        &quote_token_program,
    )?;
    require!(
        quote_inspection.profile() == MintProfile::legacy(),
        AlignmentError::InvalidWsolMint
    );

    let launch = &mut ctx.accounts.launch;
    launch.version = LAUNCH_VERSION;
    launch.status = LaunchStatus::Uninitialized;
    launch.config = config_key;
    launch.base_mint = base_mint;
    launch.quote_mint = WSOL_MINT;
    launch.base_token_program = base_token_program;
    launch.quote_token_program = LEGACY_TOKEN_PROGRAM;
    launch.base_decimals = base_inspection.decimals;
    launch.quote_decimals = WSOL_DECIMALS;
    launch.base_mint_profile = base_inspection.profile();
    launch.quote_mint_profile = MintProfile::legacy();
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
            quote_mint: WSOL_MINT,
            base_token_program: anchor_spl::token::ID,
            quote_token_program: LEGACY_TOKEN_PROGRAM,
            base_decimals: 6,
            quote_decimals: WSOL_DECIMALS,
            base_mint_profile: MintProfile::legacy(),
            quote_mint_profile: MintProfile::legacy(),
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

        assert!(launch.base_mint_profile.is_validated());
        assert!(launch.validate_registered_identity().is_ok());
        assert!(launch.require_uninitialized().is_ok());
        assert!(launch.mark_active().is_err());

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

    #[test]
    fn launch_rejects_every_mutable_wsol_identity_field() {
        let mut launch = uninitialized_launch();
        launch.base_mint = WSOL_MINT;
        assert!(launch.validate_registered_identity().is_err());

        let mut launch = uninitialized_launch();
        launch.quote_mint = Pubkey::new_unique();
        assert!(launch.validate_registered_identity().is_err());

        let mut launch = uninitialized_launch();
        launch.quote_token_program = anchor_spl::token_2022::ID;
        assert!(launch.validate_registered_identity().is_err());

        let mut launch = uninitialized_launch();
        launch.quote_decimals = WSOL_DECIMALS - 1;
        assert!(launch.validate_registered_identity().is_err());

        let mut launch = uninitialized_launch();
        launch.quote_mint_profile = MintProfile::token_2022(0, false);
        assert!(launch.validate_registered_identity().is_err());
    }
}
