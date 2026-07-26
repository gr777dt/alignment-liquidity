use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{
    core::{
        constants::{LEGACY_TOKEN_PROGRAM, WSOL_DECIMALS, WSOL_MINT},
        errors::AlignmentError,
        seeds::{CONFIG_SEED, LAUNCH_SEED},
    },
    features::{
        config::{ProtocolConfig, CONFIG_VERSION},
        launch::{Launch, MintProfile, LAUNCH_VERSION},
    },
};

/// Accounts used to initialize, fund, and permanently lock the launch's one
/// canonical Meteora DAMM v2 Compounding position.
///
/// Accounts created by the downstream initializer stay unchecked here because
/// they are unallocated System accounts before the CPI and may already hold
/// donated lamports. The handler validates every address and creation-account
/// shape before the CPI and deserializes/revalidates every created account
/// afterward.
#[derive(Accounts)]
pub struct InitializeMeteoraCompoundingPool<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.config_bump,
        has_one = operational_authority @ AlignmentError::Unauthorized,
        constraint = config.version == CONFIG_VERSION
            @ AlignmentError::InvalidConfigVersion,
    )]
    pub config: Account<'info, ProtocolConfig>,
    pub operational_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [LAUNCH_SEED, base_mint.key().as_ref()],
        bump = launch.launch_bump,
        constraint = launch.version == LAUNCH_VERSION
            @ AlignmentError::InvalidLaunchVersion,
        constraint = launch.config == config.key()
            @ AlignmentError::InvalidLaunch,
        constraint = launch.base_mint == base_mint.key()
            @ AlignmentError::InvalidLaunch,
        constraint = launch.base_mint != WSOL_MINT
            @ AlignmentError::BaseMintIsWsol,
        constraint = launch.quote_mint == WSOL_MINT
            @ AlignmentError::InvalidWsolMint,
        constraint = launch.base_token_program == base_token_program.key()
            @ AlignmentError::InvalidBaseTokenProgram,
        constraint = launch.quote_token_program == LEGACY_TOKEN_PROGRAM
            @ AlignmentError::InvalidWsolTokenProgram,
        constraint = launch.quote_decimals == WSOL_DECIMALS
            @ AlignmentError::InvalidWsolDecimals,
        constraint = launch.quote_mint_profile == MintProfile::legacy()
            @ AlignmentError::MintProfileChanged,
    )]
    pub launch: Account<'info, Launch>,
    #[account(
        constraint = base_mint.key() != WSOL_MINT
            @ AlignmentError::BaseMintIsWsol,
    )]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        address = WSOL_MINT @ AlignmentError::InvalidWsolMint,
        constraint = *quote_mint.to_account_info().owner == LEGACY_TOKEN_PROGRAM
            @ AlignmentError::InvalidWsolTokenProgram,
        constraint = quote_mint.decimals == WSOL_DECIMALS
            @ AlignmentError::InvalidWsolDecimals,
    )]
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub base_source: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub quote_source: Box<InterfaceAccount<'info, TokenAccount>>,
    pub base_token_program: Interface<'info, TokenInterface>,
    #[account(
        address = LEGACY_TOKEN_PROGRAM @ AlignmentError::InvalidWsolTokenProgram,
    )]
    pub quote_token_program: Interface<'info, TokenInterface>,
    /// CHECK: A System-owned, zero-data signing PDA. The handler validates its
    /// address, owner, data length, executable flag, bump, and SOL reserve.
    #[account(mut)]
    pub protocol_authority: UncheckedAccount<'info>,
    /// CHECK: The pinned executable program, checked by address and again by
    /// the handler before CPI.
    #[account(address = cp_amm::ID @ AlignmentError::InvalidMeteoraProgram, executable)]
    pub meteora_program: UncheckedAccount<'info>,
    /// CHECK: Pinned downstream constant PDA; checked explicitly.
    pub meteora_pool_authority: UncheckedAccount<'info>,
    /// CHECK: Canonical uninitialized customizable-pool PDA; checked before and
    /// deserialized after the initializer CPI.
    #[account(mut)]
    pub meteora_pool: UncheckedAccount<'info>,
    /// CHECK: Canonical wrapper PDA and required mint signer; checked before
    /// CPI and initialized by Meteora as a Token-2022 mint.
    #[account(mut)]
    pub position_nft_mint: UncheckedAccount<'info>,
    /// CHECK: Canonical downstream position-NFT token-account PDA.
    #[account(mut)]
    pub position_nft_account: UncheckedAccount<'info>,
    /// CHECK: Canonical downstream position PDA.
    #[account(mut)]
    pub meteora_position: UncheckedAccount<'info>,
    /// CHECK: Canonical token-A vault PDA, uninitialized before CPI.
    #[account(mut)]
    pub base_vault: UncheckedAccount<'info>,
    /// CHECK: Canonical token-B vault PDA, uninitialized before CPI.
    #[account(mut)]
    pub quote_vault: UncheckedAccount<'info>,
    /// CHECK: Canonical token-A badge address. It may be uninitialized when the
    /// mint is permissionless, and is fully validated when required.
    pub base_badge: UncheckedAccount<'info>,
    /// CHECK: Canonical token-B badge address. It may be uninitialized when the
    /// mint is permissionless, and is fully validated when required.
    pub quote_badge: UncheckedAccount<'info>,
    /// CHECK: Pinned downstream event-authority PDA; checked explicitly.
    pub meteora_event_authority: UncheckedAccount<'info>,
    pub token_2022_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

/// Accounts used to add liquidity to the already registered canonical position
/// and permanently lock exactly that addition in the same atomic instruction.
#[derive(Accounts)]
pub struct AddAndLockMeteoraLiquidity<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.config_bump,
        has_one = operational_authority @ AlignmentError::Unauthorized,
        constraint = config.version == CONFIG_VERSION
            @ AlignmentError::InvalidConfigVersion,
    )]
    pub config: Account<'info, ProtocolConfig>,
    pub operational_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [LAUNCH_SEED, base_mint.key().as_ref()],
        bump = launch.launch_bump,
        constraint = launch.version == LAUNCH_VERSION
            @ AlignmentError::InvalidLaunchVersion,
        constraint = launch.config == config.key()
            @ AlignmentError::InvalidLaunch,
        constraint = launch.base_mint == base_mint.key()
            @ AlignmentError::InvalidLaunch,
        constraint = launch.base_mint != WSOL_MINT
            @ AlignmentError::BaseMintIsWsol,
        constraint = launch.quote_mint == WSOL_MINT
            @ AlignmentError::InvalidWsolMint,
        constraint = launch.base_token_program == base_token_program.key()
            @ AlignmentError::InvalidBaseTokenProgram,
        constraint = launch.quote_token_program == LEGACY_TOKEN_PROGRAM
            @ AlignmentError::InvalidWsolTokenProgram,
        constraint = launch.quote_decimals == WSOL_DECIMALS
            @ AlignmentError::InvalidWsolDecimals,
        constraint = launch.quote_mint_profile == MintProfile::legacy()
            @ AlignmentError::MintProfileChanged,
    )]
    pub launch: Account<'info, Launch>,
    #[account(
        constraint = base_mint.key() != WSOL_MINT
            @ AlignmentError::BaseMintIsWsol,
    )]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        address = WSOL_MINT @ AlignmentError::InvalidWsolMint,
        constraint = *quote_mint.to_account_info().owner == LEGACY_TOKEN_PROGRAM
            @ AlignmentError::InvalidWsolTokenProgram,
        constraint = quote_mint.decimals == WSOL_DECIMALS
            @ AlignmentError::InvalidWsolDecimals,
    )]
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub base_source: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub quote_source: Box<InterfaceAccount<'info, TokenAccount>>,
    pub base_token_program: Interface<'info, TokenInterface>,
    #[account(
        address = LEGACY_TOKEN_PROGRAM @ AlignmentError::InvalidWsolTokenProgram,
    )]
    pub quote_token_program: Interface<'info, TokenInterface>,
    /// CHECK: Canonical System-owned signing PDA; fully validated by handler.
    pub protocol_authority: UncheckedAccount<'info>,
    /// CHECK: Pinned executable downstream program.
    #[account(address = cp_amm::ID @ AlignmentError::InvalidMeteoraProgram, executable)]
    pub meteora_program: UncheckedAccount<'info>,
    /// CHECK: Registered canonical pool; address, owner, discriminator, and
    /// frozen state are validated by the handler.
    #[account(mut)]
    pub meteora_pool: UncheckedAccount<'info>,
    /// CHECK: Registered canonical position; fully deserialized and validated.
    #[account(mut)]
    pub meteora_position: UncheckedAccount<'info>,
    /// CHECK: Stored wrapper canonical position-NFT mint.
    pub position_nft_mint: UncheckedAccount<'info>,
    #[account(mut)]
    pub position_nft_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub base_vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub quote_vault: Box<InterfaceAccount<'info, TokenAccount>>,
    /// CHECK: Canonical badge address, and fully validated when required.
    pub base_badge: UncheckedAccount<'info>,
    /// CHECK: Canonical badge address, and fully validated when required.
    pub quote_badge: UncheckedAccount<'info>,
    /// CHECK: Pinned downstream event-authority PDA; checked explicitly.
    pub meteora_event_authority: UncheckedAccount<'info>,
}
