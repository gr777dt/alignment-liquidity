use anchor_lang::prelude::*;

/// Program errors emitted by the alignment-liquidity wrapper.
///
/// Keep these errors specific enough that clients and integration tests can
/// distinguish canonical-account failures from economic-limit failures.
#[error_code]
pub enum AlignmentError {
    #[msg("The signer is not the configured protocol authority")]
    Unauthorized,
    #[msg("The protocol config version is unsupported")]
    InvalidConfigVersion,
    #[msg("The launch version is unsupported")]
    InvalidLaunchVersion,
    #[msg("The supplied protocol config is not canonical")]
    InvalidConfig,
    #[msg("The supplied launch account is not canonical")]
    InvalidLaunch,
    #[msg("The launch must be uninitialized for this operation")]
    LaunchNotUninitialized,
    #[msg("The launch must be active for this operation")]
    LaunchNotActive,
    #[msg("The launch is already active")]
    LaunchAlreadyActive,
    #[msg("The launch is missing verified state required for activation")]
    LaunchNotReady,
    #[msg("Base and quote mints must be distinct")]
    MintsMustDiffer,
    #[msg("The base mint is not owned by its supplied token program")]
    InvalidBaseTokenProgram,
    #[msg("The quote mint is not owned by its supplied token program")]
    InvalidQuoteTokenProgram,
    #[msg("The mint owner is neither the SPL Token program nor Token-2022")]
    InvalidMintOwner,
    #[msg("The mint account data is malformed or the mint is uninitialized")]
    InvalidMintData,
    #[msg("The supplied token program is neither SPL Token nor Token-2022")]
    InvalidTokenProgram,
    #[msg("The Token-2022 native mint is not supported")]
    NativeMintUnsupported,
    #[msg("The mint decimals no longer match the validated launch state")]
    MintDecimalsChanged,
    #[msg("The mint extension profile no longer matches the validated launch state")]
    MintProfileChanged,
    #[msg("The Token-2022 mint extension profile is unsupported without a badge")]
    UnsupportedMintExtensions,
    #[msg("The TransferHook extension is not completely disabled")]
    TransferHookNotDisabled,
    #[msg("A required canonical Meteora token badge is missing")]
    MissingTokenBadge,
    #[msg("The supplied Meteora token badge address is not canonical")]
    InvalidTokenBadgeAddress,
    #[msg("The Meteora token badge is owned by the wrong program")]
    InvalidTokenBadgeOwner,
    #[msg("The Meteora token badge data is invalid")]
    InvalidTokenBadgeData,
    #[msg("The Meteora token badge names a different mint")]
    InvalidTokenBadgeMint,
    #[msg("The protocol-authority PDA address or bump is invalid")]
    InvalidProtocolAuthority,
    #[msg("The protocol-authority PDA must be System Program-owned")]
    InvalidProtocolAuthorityOwner,
    #[msg("The protocol-authority PDA must have zero data")]
    ProtocolAuthorityHasData,
    #[msg("The protocol-authority PDA must not be executable")]
    ProtocolAuthorityExecutable,
    #[msg("The protocol authority cannot cover the requested rent debit and reserve")]
    InsufficientAuthorityLamports,
    #[msg("The protocol authority fell below its configured lamport reserve")]
    AuthorityReserveViolated,
    #[msg("The measured authority rent debit exceeded the caller limit")]
    RentDebitExceeded,
    #[msg("The supplied base source account is not the canonical protocol-authority ATA")]
    InvalidBaseSourceAccount,
    #[msg("The supplied quote source account is not the canonical protocol-authority ATA")]
    InvalidQuoteSourceAccount,
    #[msg("A source token account is owned by the wrong token program")]
    InvalidSourceTokenProgram,
    #[msg("A source token account names the wrong mint")]
    InvalidSourceMint,
    #[msg("A source token account has the wrong authority")]
    InvalidSourceAuthority,
    #[msg("A source token account is not initialized and usable")]
    InvalidSourceState,
    #[msg("The supplied Meteora program ID is invalid")]
    InvalidMeteoraProgram,
    #[msg("The supplied Meteora pool authority is not canonical")]
    InvalidMeteoraPoolAuthority,
    #[msg("The supplied Meteora event authority is not canonical")]
    InvalidMeteoraEventAuthority,
    #[msg("The supplied Meteora customizable pool is not canonical")]
    InvalidMeteoraPool,
    #[msg("The canonical Meteora pool is already initialized")]
    MeteoraPoolAlreadyInitialized,
    #[msg("The supplied Meteora position is not canonical")]
    InvalidMeteoraPosition,
    #[msg("The position belongs to a different Meteora pool")]
    InvalidPositionPool,
    #[msg("The supplied position-NFT mint is not canonical")]
    InvalidPositionNftMint,
    #[msg("The supplied position-NFT token account is not canonical")]
    InvalidPositionNftAccount,
    #[msg("The position-NFT token account is not owned by the protocol authority")]
    InvalidPositionNftOwner,
    #[msg("A supplied Meteora token vault is not canonical")]
    InvalidMeteoraVault,
    #[msg("The Meteora pool fee configuration does not match the frozen configuration")]
    InvalidPoolFeeConfiguration,
    #[msg("The Meteora pool activation configuration does not match the frozen configuration")]
    InvalidPoolActivationConfiguration,
    #[msg("The Meteora pool alpha-vault configuration must be disabled")]
    InvalidPoolAlphaVaultConfiguration,
    #[msg("The Meteora pool state violates a required invariant")]
    InvalidMeteoraPoolState,
    #[msg("Liquidity must be greater than zero")]
    InvalidLiquidityAmount,
    #[msg("Initial Compounding liquidity must exceed Meteora dead liquidity")]
    LiquidityDoesNotExceedDeadLiquidity,
    #[msg("The measured base-token debit exceeded the caller limit")]
    BaseDebitExceeded,
    #[msg("The measured quote-token debit exceeded the caller limit")]
    QuoteDebitExceeded,
    #[msg("A balance increased where a debit was required")]
    BalanceDebitUnderflow,
    #[msg("Checked arithmetic overflowed")]
    ArithmeticOverflow,
    #[msg("The observed permanently locked liquidity delta is incorrect")]
    PermanentLockMismatch,
    #[msg("Unlocked position liquidity remains after permanent locking")]
    UnlockedLiquidityRemains,
    #[msg("An account could not be reloaded after a Meteora CPI")]
    AccountReloadFailed,
    #[msg("A final Meteora state postcondition failed")]
    MeteoraPostconditionFailed,
}
