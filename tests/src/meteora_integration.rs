use std::{
    mem::size_of,
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use alignment_liquidity::{
    features::launch::TokenProgramKind, Launch, LaunchStatus, ProtocolConfig,
};
use anchor_lang::{
    solana_program::program_pack::Pack, AccountDeserialize, InstructionData, ToAccountMetas,
};
use solana_client::rpc_client::RpcClient;
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::{read_keypair_file, Keypair};
use solana_message::Message;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use solana_system_interface::instruction as system_instruction;
use solana_transaction::Transaction;

use crate::support::{
    assertions::{assert_log_contains, AccountSnapshot},
    constants::{
        ALIGNMENT_LIQUIDITY_ID, CP_AMM_EVENT_AUTHORITY, CP_AMM_ID, CP_AMM_POOL_AUTHORITY,
        LEGACY_TOKEN_PROGRAM, LOCAL_RPC_URL, PROTOCOL_AUTHORITY_WSOL_ATA,
        UNSUPPORTED_TOKEN_2022_BADGE, UNSUPPORTED_TOKEN_2022_MINT, WSOL_BADGE_SENTINEL,
        WSOL_DECIMALS, WSOL_MINT,
    },
    fixtures,
    instruction::{
        self as wrapper_instruction, InitializeConfigAccounts, InitializeLaunchAccounts,
    },
    pda,
    rpc::{self, token_amount},
    token,
    transaction::{self, TransactionFailure},
    SupportResult,
};

const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
const MIN_AUTHORITY_RESERVE: u64 = LAMPORTS_PER_SOL / 2;
const AUTHORITY_TARGET_BALANCE: u64 = 3 * LAMPORTS_PER_SOL;
const MAX_RENT_DEBIT: u64 = LAMPORTS_PER_SOL;
const SQRT_PRICE_ONE: u128 = 1_u128 << 64;
const INITIAL_LIQUIDITY: u128 = 1_000_000_u128 << 64;
const INITIAL_LOCKED_LIQUIDITY: u128 = INITIAL_LIQUIDITY - cp_amm::DEAD_LIQUIDITY;
const INITIAL_SOURCE_AMOUNT: u64 = 5_000_000;
const MAX_INITIAL_TOKEN_DEBIT: u64 = 2_000_000;
const EXPECTED_INITIAL_TRANSFER_FEE_BASE_DEBIT: u64 = 1_010_000;
const EXPECTED_INITIAL_WSOL_DEBIT: u64 = 1_000_000;
const ADD_LIQUIDITY_DELTA: u128 = 10_000_u128 << 64;
const MAX_ADD_TOKEN_DEBIT: u64 = 50_000;
const EXPECTED_ADD_TOKEN_DEBIT: u64 = 10_000;
const MAX_COMPUTE_UNITS: u32 = 1_400_000;
const PREFUND_LAMPORTS: u64 = 1;
const BASE_VAULT_TOKEN_DONATION: u64 = 7_777;
const WSOL_VAULT_TOKEN_DONATION: u64 = 8_888;
const WSOL_SOURCE_LAMPORT_DONATION: u64 = 333;
const WSOL_VAULT_LAMPORT_DONATION: u64 = 444;

static SERIAL_VALIDATOR: Mutex<()> = Mutex::new(());

struct Harness {
    rpc: RpcClient,
    payer: Keypair,
    config: Pubkey,
    protocol_authority: Pubkey,
}

#[derive(Clone, Copy, Debug)]
struct Asset {
    mint: Pubkey,
    token_program: Pubkey,
    source: Pubkey,
}

#[derive(Clone, Copy, Debug)]
enum MintKind {
    Legacy(u8),
    TransferFee(u8),
    UnsupportedFixture,
}

#[derive(Clone, Copy, Debug)]
struct PoolCase {
    base: Asset,
    quote: Asset,
    launch: Pubkey,
    pool: Pubkey,
    position_nft_mint: Pubkey,
    position_nft_account: Pubkey,
    position: Pubkey,
    base_vault: Pubkey,
    quote_vault: Pubkey,
    base_badge: Pubkey,
    quote_badge: Pubkey,
}

#[derive(Clone, Copy, Debug)]
struct InitArgs {
    init_sqrt_price: u128,
    initial_liquidity: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
    max_rent_debit_lamports: u64,
}

impl Default for InitArgs {
    fn default() -> Self {
        Self {
            init_sqrt_price: SQRT_PRICE_ONE,
            initial_liquidity: INITIAL_LIQUIDITY,
            max_base_debit: MAX_INITIAL_TOKEN_DEBIT,
            max_quote_debit: MAX_INITIAL_TOKEN_DEBIT,
            max_rent_debit_lamports: MAX_RENT_DEBIT,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct InitOverrides {
    pool: Option<Pubkey>,
    position: Option<Pubkey>,
    position_nft_mint: Option<Pubkey>,
    position_nft_account: Option<Pubkey>,
    base_source: Option<Pubkey>,
    base_token_program: Option<Pubkey>,
    base_vault: Option<Pubkey>,
    base_badge: Option<Pubkey>,
}

#[derive(Clone, Copy, Debug)]
struct WsolVaultPrefundCase {
    label: &'static str,
    base_tag: u8,
    prefund_lamports: u64,
    expected_surplus: u64,
}

fn validator_guard() -> MutexGuard<'static, ()> {
    SERIAL_VALIDATOR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn deterministic_keypair(tag: u8) -> Keypair {
    Keypair::new_from_array([tag; 32])
}

fn wallet_path() -> PathBuf {
    std::env::var_os("ANCHOR_WALLET")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").expect("HOME must be set for the Anchor wallet");
            PathBuf::from(home).join(".config/solana/id.json")
        })
}

fn initialize_launch_instruction(harness: &Harness, case: &PoolCase) -> Instruction {
    wrapper_instruction::initialize_launch(InitializeLaunchAccounts {
        config: harness.config,
        operational_authority: harness.payer.pubkey(),
        base_mint: case.base.mint,
        quote_mint: case.quote.mint,
        base_token_program: case.base.token_program,
        quote_token_program: case.quote.token_program,
        base_badge: case.base_badge,
        launch: case.launch,
    })
}

fn initialize_pool_instruction(
    harness: &Harness,
    case: &PoolCase,
    args: InitArgs,
    overrides: InitOverrides,
) -> Instruction {
    Instruction {
        program_id: ALIGNMENT_LIQUIDITY_ID,
        accounts: alignment_liquidity::accounts::InitializeMeteoraCompoundingPool {
            config: harness.config,
            operational_authority: harness.payer.pubkey(),
            launch: case.launch,
            base_mint: case.base.mint,
            quote_mint: case.quote.mint,
            base_source: overrides.base_source.unwrap_or(case.base.source),
            quote_source: case.quote.source,
            base_token_program: overrides
                .base_token_program
                .unwrap_or(case.base.token_program),
            quote_token_program: case.quote.token_program,
            protocol_authority: harness.protocol_authority,
            meteora_program: CP_AMM_ID,
            meteora_pool_authority: CP_AMM_POOL_AUTHORITY,
            meteora_pool: overrides.pool.unwrap_or(case.pool),
            position_nft_mint: overrides
                .position_nft_mint
                .unwrap_or(case.position_nft_mint),
            position_nft_account: overrides
                .position_nft_account
                .unwrap_or(case.position_nft_account),
            meteora_position: overrides.position.unwrap_or(case.position),
            base_vault: overrides.base_vault.unwrap_or(case.base_vault),
            quote_vault: case.quote_vault,
            base_badge: overrides.base_badge.unwrap_or(case.base_badge),
            quote_badge: case.quote_badge,
            meteora_event_authority: CP_AMM_EVENT_AUTHORITY,
            token_2022_program: spl_token_2022::ID,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: alignment_liquidity::instruction::InitializeMeteoraCompoundingPool {
            init_sqrt_price: args.init_sqrt_price,
            initial_liquidity: args.initial_liquidity,
            max_base_debit: args.max_base_debit,
            max_quote_debit: args.max_quote_debit,
            max_rent_debit_lamports: args.max_rent_debit_lamports,
        }
        .data(),
    }
}

fn add_and_lock_instruction(
    harness: &Harness,
    case: &PoolCase,
    liquidity_delta: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
) -> Instruction {
    Instruction {
        program_id: ALIGNMENT_LIQUIDITY_ID,
        accounts: alignment_liquidity::accounts::AddAndLockMeteoraLiquidity {
            config: harness.config,
            operational_authority: harness.payer.pubkey(),
            launch: case.launch,
            base_mint: case.base.mint,
            quote_mint: case.quote.mint,
            base_source: case.base.source,
            quote_source: case.quote.source,
            base_token_program: case.base.token_program,
            quote_token_program: case.quote.token_program,
            protocol_authority: harness.protocol_authority,
            meteora_program: CP_AMM_ID,
            meteora_pool: case.pool,
            meteora_position: case.position,
            position_nft_mint: case.position_nft_mint,
            position_nft_account: case.position_nft_account,
            base_vault: case.base_vault,
            quote_vault: case.quote_vault,
            base_badge: case.base_badge,
            quote_badge: case.quote_badge,
            meteora_event_authority: CP_AMM_EVENT_AUTHORITY,
        }
        .to_account_metas(None),
        data: alignment_liquidity::instruction::AddAndLockMeteoraLiquidity {
            liquidity_delta,
            max_base_debit,
            max_quote_debit,
        }
        .data(),
    }
}

fn swap_instruction(
    harness: &Harness,
    case: &PoolCase,
    input_token_account: Pubkey,
    output_token_account: Pubkey,
    amount_in: u64,
) -> Instruction {
    let mut accounts = cp_amm::accounts::SwapCtx {
        pool_authority: CP_AMM_POOL_AUTHORITY,
        pool: case.pool,
        input_token_account,
        output_token_account,
        token_a_vault: case.base_vault,
        token_b_vault: case.quote_vault,
        token_a_mint: case.base.mint,
        token_b_mint: case.quote.mint,
        payer: harness.payer.pubkey(),
        token_a_program: case.base.token_program,
        token_b_program: case.quote.token_program,
        referral_token_account: None,
        event_authority: CP_AMM_EVENT_AUTHORITY,
        program: CP_AMM_ID,
    }
    .to_account_metas(None);
    accounts.push(AccountMeta::new_readonly(
        solana_pubkey::pubkey!("Sysvar1nstructions1111111111111111111111111"),
        false,
    ));
    Instruction {
        program_id: CP_AMM_ID,
        accounts,
        data: cp_amm::instruction::Swap {
            _params: cp_amm::SwapParameters {
                amount_in,
                minimum_amount_out: 0,
            },
        }
        .data(),
    }
}

fn remove_liquidity_instruction(
    harness: &Harness,
    case: &PoolCase,
    liquidity_delta: u128,
) -> Instruction {
    Instruction {
        program_id: CP_AMM_ID,
        accounts: cp_amm::accounts::RemoveLiquidityCtx {
            pool_authority: CP_AMM_POOL_AUTHORITY,
            pool: case.pool,
            position: case.position,
            token_a_account: case.base.source,
            token_b_account: case.quote.source,
            token_a_vault: case.base_vault,
            token_b_vault: case.quote_vault,
            token_a_mint: case.base.mint,
            token_b_mint: case.quote.mint,
            position_nft_account: case.position_nft_account,
            signer: harness.protocol_authority,
            token_a_program: case.base.token_program,
            token_b_program: case.quote.token_program,
            event_authority: CP_AMM_EVENT_AUTHORITY,
            program: CP_AMM_ID,
        }
        .to_account_metas(None),
        data: cp_amm::instruction::RemoveLiquidity {
            params: cp_amm::RemoveLiquidityParameters {
                liquidity_delta,
                token_a_amount_threshold: 0,
                token_b_amount_threshold: 0,
            },
        }
        .data(),
    }
}

fn compute_budget_instruction() -> Instruction {
    ComputeBudgetInstruction::set_compute_unit_limit(MAX_COMPUTE_UNITS)
}

fn send_wrapper_instruction(
    harness: &Harness,
    instruction: Instruction,
) -> Result<Signature, TransactionFailure> {
    transaction::send_transaction(
        &harness.rpc,
        &harness.payer,
        &[compute_budget_instruction(), instruction],
        &[],
    )
}

fn send_wrapper_failure(harness: &Harness, instruction: Instruction) -> TransactionFailure {
    send_wrapper_instruction(harness, instruction).expect_err("transaction must fail")
}

fn harness() -> SupportResult<Harness> {
    let rpc = rpc::wait_for_validator(LOCAL_RPC_URL, Duration::from_secs(30))?;
    let payer = read_keypair_file(wallet_path())
        .map_err(|error| format!("failed to read Anchor wallet: {error}"))?;

    for _ in 0..4 {
        if rpc.get_balance(&payer.pubkey())? >= 10 * LAMPORTS_PER_SOL {
            break;
        }
        rpc::request_airdrop(&rpc, &payer.pubkey(), 5 * LAMPORTS_PER_SOL)?;
    }

    let (config, _) = pda::protocol_config();
    let (protocol_authority, _) = pda::protocol_authority(&config);
    if rpc::optional_account(&rpc, &config)?.is_none() {
        transaction::send_transaction(
            &rpc,
            &payer,
            &[wrapper_instruction::initialize_config(
                InitializeConfigAccounts::canonical(payer.pubkey()),
                MIN_AUTHORITY_RESERVE,
                payer.pubkey(),
            )],
            &[],
        )?;
    }

    let stored_config = read_config(&rpc, &config)?;
    if stored_config.operational_authority != payer.pubkey()
        || stored_config.min_authority_reserve_lamports != MIN_AUTHORITY_RESERVE
    {
        return Err("validator Config belongs to another test run; reset the ledger".into());
    }

    let authority_lamports = rpc::lamports(&rpc, &protocol_authority)?;
    if authority_lamports < AUTHORITY_TARGET_BALANCE {
        transaction::send_transaction(
            &rpc,
            &payer,
            &[system_instruction::transfer(
                &payer.pubkey(),
                &protocol_authority,
                AUTHORITY_TARGET_BALANCE - authority_lamports,
            )],
            &[],
        )?;
    }

    Ok(Harness {
        rpc,
        payer,
        config,
        protocol_authority,
    })
}

fn create_transfer_fee_mint(harness: &Harness, mint: &Keypair, decimals: u8) -> SupportResult<()> {
    use spl_token_2022::{extension::ExtensionType, state::Mint};

    let mint_len =
        ExtensionType::try_calculate_account_len::<Mint>(&[ExtensionType::TransferFeeConfig])?;
    let rent = harness
        .rpc
        .get_minimum_balance_for_rent_exemption(mint_len)?;
    let create = system_instruction::create_account(
        &harness.payer.pubkey(),
        &mint.pubkey(),
        rent,
        u64::try_from(mint_len)?,
        &spl_token_2022::ID,
    );
    let initialize_transfer_fee =
        spl_token_2022::extension::transfer_fee::instruction::initialize_transfer_fee_config(
            &spl_token_2022::ID,
            &mint.pubkey(),
            Some(&harness.payer.pubkey()),
            Some(&harness.payer.pubkey()),
            100,
            10_000,
        )?;
    let initialize_mint = spl_token_2022::instruction::initialize_mint2(
        &spl_token_2022::ID,
        &mint.pubkey(),
        &harness.payer.pubkey(),
        None,
        decimals,
    )?;
    transaction::send_transaction(
        &harness.rpc,
        &harness.payer,
        &[create, initialize_transfer_fee, initialize_mint],
        &[mint],
    )?;
    Ok(())
}

fn create_asset(harness: &Harness, kind: MintKind) -> SupportResult<Asset> {
    let (mint, token_program, mint_authority) = match kind {
        MintKind::Legacy(tag) => {
            let mint = deterministic_keypair(tag);
            if rpc::account_exists(&harness.rpc, &mint.pubkey())? {
                return Err(format!(
                    "deterministic mint {} already exists; reset the validator ledger",
                    mint.pubkey()
                )
                .into());
            }
            token::create_mint(
                &harness.rpc,
                &harness.payer,
                &mint,
                &harness.payer.pubkey(),
                None,
                6,
                &spl_token::ID,
            )?;
            (mint.pubkey(), spl_token::ID, None)
        }
        MintKind::TransferFee(tag) => {
            let mint = deterministic_keypair(tag);
            if rpc::account_exists(&harness.rpc, &mint.pubkey())? {
                return Err(format!(
                    "deterministic mint {} already exists; reset the validator ledger",
                    mint.pubkey()
                )
                .into());
            }
            create_transfer_fee_mint(harness, &mint, 6)?;
            (mint.pubkey(), spl_token_2022::ID, None)
        }
        MintKind::UnsupportedFixture => {
            fixtures::assert_unsupported_mint_and_badge_loaded(&harness.rpc)?;
            (
                UNSUPPORTED_TOKEN_2022_MINT,
                spl_token_2022::ID,
                Some(fixtures::fixture_authority()),
            )
        }
    };

    let source = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.protocol_authority,
        &mint,
        &token_program,
    )?;
    let authority = mint_authority.as_ref().unwrap_or(&harness.payer);
    token::mint_to(
        &harness.rpc,
        &harness.payer,
        &mint,
        &source,
        authority,
        INITIAL_SOURCE_AMOUNT,
        &token_program,
    )?;

    Ok(Asset {
        mint,
        token_program,
        source,
    })
}

fn create_wsol_asset(harness: &Harness) -> SupportResult<Asset> {
    let source = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.protocol_authority,
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    assert_eq!(source, PROTOCOL_AUTHORITY_WSOL_ATA);
    token::fund_and_sync_native_wsol(&harness.rpc, &harness.payer, &source, INITIAL_SOURCE_AMOUNT)?;

    let native = token::read_native_token_account(&harness.rpc, &source)?;
    assert_eq!(native.token.mint, WSOL_MINT);
    assert_eq!(native.token.authority, harness.protocol_authority);
    assert!(native.token.amount >= INITIAL_SOURCE_AMOUNT);

    Ok(Asset {
        mint: WSOL_MINT,
        token_program: LEGACY_TOKEN_PROGRAM,
        source,
    })
}

fn pool_case(base: Asset, quote: Asset) -> PoolCase {
    let (launch, _) = pda::launch(&base.mint);
    let (pool, _) = pda::customizable_pool(&base.mint, &quote.mint);
    let (position_nft_mint, _) = pda::wrapper_position_mint(&launch);
    let (position_nft_account, _) = pda::position_nft_account(&position_nft_mint);
    let (position, _) = pda::position(&position_nft_mint);
    let (base_vault, _) = pda::pool_vault(&base.mint, &pool);
    let (quote_vault, _) = pda::pool_vault(&quote.mint, &pool);
    let (base_badge, _) = pda::token_badge(&base.mint);
    let (quote_badge, _) = pda::token_badge(&quote.mint);
    PoolCase {
        base,
        quote,
        launch,
        pool,
        position_nft_mint,
        position_nft_account,
        position,
        base_vault,
        quote_vault,
        base_badge,
        quote_badge,
    }
}

fn create_launch(harness: &Harness, base: Asset, quote: Asset) -> SupportResult<PoolCase> {
    let case = pool_case(base, quote);
    send_wrapper_instruction(harness, initialize_launch_instruction(harness, &case))?;
    Ok(case)
}

fn prepare_case(
    harness: &Harness,
    base_kind: MintKind,
    quote_kind: MintKind,
) -> SupportResult<PoolCase> {
    let base = create_asset(harness, base_kind)?;
    let quote = create_asset(harness, quote_kind)?;
    create_launch(harness, base, quote)
}

fn prepare_wsol_case(harness: &Harness, base_kind: MintKind) -> SupportResult<PoolCase> {
    let base = create_asset(harness, base_kind)?;
    let quote = create_wsol_asset(harness)?;
    let case = create_launch(harness, base, quote)?;
    assert_eq!(case.quote.mint, WSOL_MINT);
    assert_eq!(case.quote.token_program, LEGACY_TOKEN_PROGRAM);
    assert_eq!(case.quote.source, PROTOCOL_AUTHORITY_WSOL_ATA);
    assert_eq!(case.quote_badge, WSOL_BADGE_SENTINEL);
    Ok(case)
}

fn initialize_case(harness: &Harness, case: &PoolCase) -> SupportResult<()> {
    send_wrapper_instruction(
        harness,
        initialize_pool_instruction(harness, case, InitArgs::default(), InitOverrides::default()),
    )?;
    Ok(())
}

fn read_config(rpc_client: &RpcClient, address: &Pubkey) -> SupportResult<ProtocolConfig> {
    let account = rpc::account(rpc_client, address)?;
    let mut data = account.data.as_slice();
    ProtocolConfig::try_deserialize(&mut data).map_err(Into::into)
}

fn read_launch(rpc_client: &RpcClient, address: &Pubkey) -> SupportResult<Launch> {
    let account = rpc::account(rpc_client, address)?;
    let mut data = account.data.as_slice();
    Launch::try_deserialize(&mut data).map_err(Into::into)
}

fn read_pool(rpc_client: &RpcClient, address: &Pubkey) -> SupportResult<cp_amm::state::Pool> {
    let account = rpc::account(rpc_client, address)?;
    if account.owner != CP_AMM_ID || account.data.len() != 8 + size_of::<cp_amm::state::Pool>() {
        return Err(format!("invalid Meteora Pool account at {address}").into());
    }
    Ok(bytemuck::pod_read_unaligned(&account.data[8..]))
}

fn read_position(
    rpc_client: &RpcClient,
    address: &Pubkey,
) -> SupportResult<cp_amm::state::Position> {
    let account = rpc::account(rpc_client, address)?;
    if account.owner != CP_AMM_ID || account.data.len() != 8 + size_of::<cp_amm::state::Position>()
    {
        return Err(format!("invalid Meteora Position account at {address}").into());
    }
    Ok(bytemuck::pod_read_unaligned(&account.data[8..]))
}

fn capture_accounts(
    rpc_client: &RpcClient,
    addresses: &[Pubkey],
) -> SupportResult<Vec<AccountSnapshot>> {
    addresses
        .iter()
        .copied()
        .map(|address| AccountSnapshot::capture(rpc_client, address))
        .collect()
}

fn assert_accounts_unchanged(
    rpc_client: &RpcClient,
    snapshots: &[AccountSnapshot],
) -> SupportResult<()> {
    for snapshot in snapshots {
        snapshot.assert_unchanged(rpc_client)?;
    }
    Ok(())
}

fn assert_active_launch_identity(launch: &Launch, harness: &Harness, case: &PoolCase) {
    assert_eq!(launch.status, LaunchStatus::Active);
    assert_eq!(launch.config, harness.config);
    assert_eq!(launch.base_mint, case.base.mint);
    assert_eq!(launch.quote_mint, case.quote.mint);
    assert_eq!(launch.base_token_program, case.base.token_program);
    assert_eq!(launch.quote_token_program, case.quote.token_program);
    assert_eq!(launch.meteora_pool, case.pool);
    assert_eq!(launch.meteora_position, case.position);
    assert_eq!(launch.position_nft_mint, case.position_nft_mint);
    assert_eq!(launch.position_nft_account, case.position_nft_account);
}

fn assert_fully_locked(position: &cp_amm::state::Position, expected_locked: u128) {
    assert_eq!(position.unlocked_liquidity, 0);
    assert_eq!(position.vested_liquidity, 0);
    assert_eq!(position.permanent_locked_liquidity, expected_locked);
}

fn assert_vault_coherence(
    harness: &Harness,
    case: &PoolCase,
    pool: &cp_amm::state::Pool,
) -> SupportResult<()> {
    assert_eq!(
        token_amount(&harness.rpc, &case.base_vault)?,
        pool.token_a_amount + pool.protocol_a_fee
    );
    assert_eq!(
        token_amount(&harness.rpc, &case.quote_vault)?,
        pool.token_b_amount + pool.protocol_b_fee
    );
    Ok(())
}

fn assert_failure_has_logs(failure: &TransactionFailure) {
    assert!(
        !failure.logs.is_empty(),
        "expected preflight program logs; error: {}",
        failure.error
    );
}

fn assert_profile_kind(launch: &Launch, base: TokenProgramKind, quote: TokenProgramKind) {
    assert_eq!(launch.base_mint_profile.token_program_kind, base);
    assert_eq!(launch.quote_mint_profile.token_program_kind, quote);
}

fn wrong_address(tag: u8) -> Pubkey {
    deterministic_keypair(tag).pubkey()
}

fn debit(before: u64, after: u64) -> u64 {
    before
        .checked_sub(after)
        .expect("balance must not increase")
}

fn downstream_creation_accounts(case: &PoolCase) -> [Pubkey; 6] {
    [
        case.pool,
        case.position,
        case.position_nft_mint,
        case.position_nft_account,
        case.base_vault,
        case.quote_vault,
    ]
}

fn assert_initialized_creation_accounts(
    harness: &Harness,
    case: &PoolCase,
    prefund_lamports: [u64; 6],
) -> SupportResult<u64> {
    use anchor_lang::solana_program::program_option::COption;
    use spl_token_2022::{
        extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions},
        state::Mint,
    };

    let expected_owners = [
        (case.pool, CP_AMM_ID),
        (case.position, CP_AMM_ID),
        (case.position_nft_mint, spl_token_2022::ID),
        (case.position_nft_account, spl_token_2022::ID),
        (case.base_vault, case.base.token_program),
        (case.quote_vault, LEGACY_TOKEN_PROGRAM),
    ];
    let mut expected_authority_rent_debit = 0_u64;
    for ((address, expected_owner), prefund_lamports) in
        expected_owners.into_iter().zip(prefund_lamports)
    {
        let account = rpc::account(&harness.rpc, &address)?;
        assert_eq!(account.owner, expected_owner);
        assert!(!account.data.is_empty());
        assert!(!account.executable);
        let rent = harness
            .rpc
            .get_minimum_balance_for_rent_exemption(account.data.len())?;
        assert!(account.lamports >= rent);
        expected_authority_rent_debit = expected_authority_rent_debit
            .checked_add(rent.saturating_sub(prefund_lamports))
            .ok_or("downstream rent total overflow")?;
    }

    assert_eq!(
        rpc::account(&harness.rpc, &case.pool)?.data.len(),
        8 + size_of::<cp_amm::state::Pool>()
    );
    assert_eq!(
        rpc::account(&harness.rpc, &case.position)?.data.len(),
        8 + size_of::<cp_amm::state::Position>()
    );
    let position_mint_account = rpc::account(&harness.rpc, &case.position_nft_mint)?;
    assert_eq!(position_mint_account.data.len(), 465);
    let position_mint = StateWithExtensions::<Mint>::unpack(position_mint_account.data.as_slice())?;
    assert_eq!(position_mint.base.supply, 1);
    assert_eq!(position_mint.base.decimals, 0);
    assert!(position_mint.base.is_initialized);
    assert_eq!(
        position_mint.base.mint_authority,
        COption::Some(CP_AMM_POOL_AUTHORITY)
    );
    assert_eq!(
        position_mint.base.freeze_authority,
        COption::Some(case.pool)
    );
    let position_mint_extensions = position_mint.get_extension_types()?;
    assert_eq!(position_mint_extensions.len(), 3);
    for expected_extension in [
        ExtensionType::MetadataPointer,
        ExtensionType::MintCloseAuthority,
        ExtensionType::TokenMetadata,
    ] {
        assert!(position_mint_extensions.contains(&expected_extension));
    }

    assert_eq!(
        rpc::account(&harness.rpc, &case.position_nft_account)?
            .data
            .len(),
        spl_token_2022::state::Account::LEN
    );
    assert_eq!(
        rpc::account(&harness.rpc, &case.base_vault)?.data.len(),
        ExtensionType::try_calculate_account_len::<spl_token_2022::state::Account>(&[
            ExtensionType::TransferFeeAmount,
        ])?
    );
    assert_eq!(
        rpc::account(&harness.rpc, &case.quote_vault)?.data.len(),
        spl_token::state::Account::LEN
    );

    Ok(expected_authority_rent_debit)
}

fn vault_surpluses(
    harness: &Harness,
    case: &PoolCase,
    pool: &cp_amm::state::Pool,
) -> SupportResult<alignment_liquidity::features::meteora::fee::VaultSurpluses> {
    alignment_liquidity::features::meteora::fee::capture_compounding_vault_surpluses(
        pool,
        token_amount(&harness.rpc, &case.base_vault)?,
        token_amount(&harness.rpc, &case.quote_vault)?,
    )
    .map_err(|error| format!("vault surplus calculation failed: {error}").into())
}

fn run_wsol_vault_prefund_initialization_case(
    harness: &Harness,
    quote: Asset,
    boundary: WsolVaultPrefundCase,
    native_rent_reserve: u64,
) -> SupportResult<()> {
    let base = create_asset(harness, MintKind::TransferFee(boundary.base_tag))?;
    let case = create_launch(harness, base, quote)?;
    assert_eq!(case.quote.mint, WSOL_MINT);
    assert_eq!(case.quote.token_program, LEGACY_TOKEN_PROGRAM);
    assert_eq!(case.quote.source, PROTOCOL_AUTHORITY_WSOL_ATA);
    assert_eq!(case.quote_badge, WSOL_BADGE_SENTINEL);

    let prefunded_accounts = downstream_creation_accounts(&case);
    for address in prefunded_accounts {
        assert!(rpc::optional_account(&harness.rpc, &address)?.is_none());
    }
    let prefund_lamports = [
        PREFUND_LAMPORTS,
        PREFUND_LAMPORTS,
        PREFUND_LAMPORTS,
        PREFUND_LAMPORTS,
        PREFUND_LAMPORTS,
        boundary.prefund_lamports,
    ];
    let base_before = token_amount(&harness.rpc, &case.base.source)?;
    let quote_source_before = token::read_native_token_account(&harness.rpc, &case.quote.source)?;
    let quote_before = quote_source_before.token.amount;
    let authority_before = rpc::lamports(&harness.rpc, &harness.protocol_authority)?;
    assert_eq!(quote_source_before.token.mint, WSOL_MINT);
    assert_eq!(
        quote_source_before.token.authority,
        harness.protocol_authority
    );
    assert_eq!(quote_source_before.unsynchronized_lamport_surplus, 0);

    let mut initialization_instructions =
        Vec::with_capacity(prefunded_accounts.len().saturating_add(2));
    initialization_instructions.push(compute_budget_instruction());
    for (address, prefund_lamports) in prefunded_accounts.into_iter().zip(prefund_lamports) {
        if prefund_lamports > 0 {
            initialization_instructions.push(system_instruction::transfer(
                &harness.payer.pubkey(),
                &address,
                prefund_lamports,
            ));
        }
    }
    initialization_instructions.push(initialize_pool_instruction(
        harness,
        &case,
        InitArgs::default(),
        InitOverrides::default(),
    ));
    transaction::send_transaction(
        &harness.rpc,
        &harness.payer,
        &initialization_instructions,
        &[],
    )?;

    let launch = read_launch(&harness.rpc, &case.launch)?;
    let pool = read_pool(&harness.rpc, &case.pool)?;
    let position = read_position(&harness.rpc, &case.position)?;
    let base_after = token_amount(&harness.rpc, &case.base.source)?;
    let quote_source_after = token::read_native_token_account(&harness.rpc, &case.quote.source)?;
    let quote_after = quote_source_after.token.amount;
    let authority_after = rpc::lamports(&harness.rpc, &harness.protocol_authority)?;
    let base_debit = debit(base_before, base_after);
    let quote_debit = debit(quote_before, quote_after);
    let rent_debit = debit(authority_before, authority_after);
    let expected_rent_debit =
        assert_initialized_creation_accounts(harness, &case, prefund_lamports)?;
    assert_eq!(rent_debit, expected_rent_debit);
    assert_eq!(
        quote_source_after.unsynchronized_lamport_surplus,
        quote_source_before.unsynchronized_lamport_surplus
    );

    assert_active_launch_identity(&launch, harness, &case);
    assert_profile_kind(
        &launch,
        TokenProgramKind::Token2022,
        TokenProgramKind::Legacy,
    );
    assert_ne!(launch.base_mint_profile.extension_flags, 0);
    assert!(!launch.base_mint_profile.requires_badge);
    assert_eq!(launch.quote_mint_profile.extension_flags, 0);
    assert!(!launch.quote_mint_profile.requires_badge);
    assert_eq!(launch.quote_mint, WSOL_MINT);
    assert_eq!(launch.quote_token_program, LEGACY_TOKEN_PROGRAM);
    assert_eq!(launch.quote_decimals, WSOL_DECIMALS);
    assert_eq!(launch.cumulative_base_deposited, base_debit);
    assert_eq!(launch.cumulative_quote_deposited, quote_debit);
    assert_eq!(launch.cumulative_liquidity_locked, INITIAL_LOCKED_LIQUIDITY);
    assert_eq!(base_debit, EXPECTED_INITIAL_TRANSFER_FEE_BASE_DEBIT);
    assert_eq!(quote_debit, EXPECTED_INITIAL_WSOL_DEBIT);
    assert!(base_debit > pool.token_a_amount);
    assert_eq!(quote_debit, pool.token_b_amount);
    assert!(base_debit <= MAX_INITIAL_TOKEN_DEBIT);
    assert!(quote_debit <= MAX_INITIAL_TOKEN_DEBIT);
    assert!(rent_debit > 0 && rent_debit <= MAX_RENT_DEBIT);
    assert!(authority_after >= MIN_AUTHORITY_RESERVE);

    assert_eq!(pool.creator, harness.protocol_authority);
    assert_eq!(pool.token_a_mint, case.base.mint);
    assert_eq!(pool.token_b_mint, case.quote.mint);
    assert_eq!(pool.token_a_vault, case.base_vault);
    assert_eq!(pool.token_b_vault, case.quote_vault);
    assert_eq!(pool.sqrt_price, SQRT_PRICE_ONE);
    assert_eq!(pool.liquidity, INITIAL_LIQUIDITY);
    assert_eq!(pool.permanent_lock_liquidity, INITIAL_LOCKED_LIQUIDITY);
    assert_eq!(pool.metrics.total_position, 1);
    assert_eq!(pool.collect_fee_mode, 2);
    assert_eq!(pool.pool_fees.compounding_fee_bps, 10_000);
    assert_eq!(pool.token_a_flag, 1);
    assert_eq!(pool.token_b_flag, 0);
    assert!(pool.activation_point > 0);
    assert_eq!(pool.protocol_a_fee, 0);
    assert_eq!(pool.protocol_b_fee, 0);

    let base_vault_amount = token_amount(&harness.rpc, &case.base_vault)?;
    let base_tracked = pool
        .token_a_amount
        .checked_add(pool.protocol_a_fee)
        .ok_or("initial base tracked amount overflow")?;
    assert_eq!(
        base_vault_amount
            .checked_sub(base_tracked)
            .ok_or("initial base vault deficit")?,
        0
    );

    let quote_vault = token::read_native_token_account(&harness.rpc, &case.quote_vault)?;
    assert_eq!(quote_vault.token.mint, WSOL_MINT);
    assert_eq!(quote_vault.token.authority, CP_AMM_POOL_AUTHORITY);
    assert_eq!(quote_vault.native_reserve, native_rent_reserve);
    let tracked_wsol = pool
        .token_b_amount
        .checked_sub(pool.protocol_b_fee)
        .ok_or("initial WSOL tracked amount underflow")?;
    let observed_surplus = quote_vault
        .token
        .amount
        .checked_sub(tracked_wsol)
        .ok_or("initial WSOL vault deficit")?;
    assert_eq!(observed_surplus, boundary.expected_surplus);
    assert_eq!(
        quote_vault.token.amount,
        tracked_wsol
            .checked_add(boundary.expected_surplus)
            .ok_or("initial WSOL physical amount overflow")?
    );
    assert_eq!(quote_vault.unsynchronized_lamport_surplus, 0);
    assert_eq!(
        quote_vault.lamports,
        boundary
            .prefund_lamports
            .max(native_rent_reserve)
            .checked_add(quote_debit)
            .ok_or("initial WSOL vault lamports overflow")?
    );

    assert_eq!(position.pool, case.pool);
    assert_eq!(position.nft_mint, case.position_nft_mint);
    assert_fully_locked(&position, INITIAL_LOCKED_LIQUIDITY);
    let nft = token::read_token_account(
        &harness.rpc,
        &case.position_nft_account,
        &spl_token_2022::ID,
    )?;
    assert_eq!(nft.mint, case.position_nft_mint);
    assert_eq!(nft.authority, harness.protocol_authority);
    assert_eq!(nft.amount, 1);
    assert_eq!(
        rpc::account(&harness.rpc, &case.position_nft_mint)?.owner,
        spl_token_2022::ID
    );

    println!(
        "PHASE4_OPTION1_PREFUND_BOUNDARY_OK label={} prefund={} reserve={} expected_surplus={} observed_surplus={}",
        boundary.label,
        boundary.prefund_lamports,
        native_rent_reserve,
        boundary.expected_surplus,
        observed_surplus
    );
    Ok(())
}

fn run_test_1_initialize_and_permanently_lock() -> SupportResult<()> {
    let harness = harness()?;
    let native_rent_reserve = harness
        .rpc
        .get_minimum_balance_for_rent_exemption(spl_token::state::Account::LEN)?;
    assert!(native_rent_reserve > 1);
    let quote = create_wsol_asset(&harness)?;
    let larger_surplus = 777_777;
    let boundary_cases = [
        WsolVaultPrefundCase {
            label: "zero",
            base_tag: 11,
            prefund_lamports: 0,
            expected_surplus: 0,
        },
        WsolVaultPrefundCase {
            label: "below_r",
            base_tag: 12,
            prefund_lamports: 1,
            expected_surplus: 0,
        },
        WsolVaultPrefundCase {
            label: "equal_r",
            base_tag: 13,
            prefund_lamports: native_rent_reserve,
            expected_surplus: 0,
        },
        WsolVaultPrefundCase {
            label: "r_plus_one",
            base_tag: 14,
            prefund_lamports: native_rent_reserve.checked_add(1).ok_or("R + 1 overflow")?,
            expected_surplus: 1,
        },
        WsolVaultPrefundCase {
            label: "above_r_larger",
            base_tag: 15,
            prefund_lamports: native_rent_reserve
                .checked_add(larger_surplus)
                .ok_or("larger above-R prefund overflow")?,
            expected_surplus: larger_surplus,
        },
    ];

    for boundary in boundary_cases {
        run_wsol_vault_prefund_initialization_case(&harness, quote, boundary, native_rent_reserve)?;
    }
    Ok(())
}

fn run_test_2_reject_duplicate_initialization() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_case(&harness, MintKind::Legacy(21), MintKind::Legacy(22))?;
    initialize_case(&harness, &case)?;

    let original_snapshots = capture_accounts(
        &harness.rpc,
        &[
            case.launch,
            case.pool,
            case.position,
            case.position_nft_mint,
            case.position_nft_account,
            case.base.source,
            case.quote.source,
            case.base_vault,
            case.quote_vault,
        ],
    )?;
    let duplicate = send_wrapper_failure(
        &harness,
        initialize_pool_instruction(
            &harness,
            &case,
            InitArgs::default(),
            InitOverrides::default(),
        ),
    );
    assert_failure_has_logs(&duplicate);
    assert_log_contains(&duplicate, "launch must be uninitialized");
    assert_accounts_unchanged(&harness.rpc, &original_snapshots)?;

    let reversed = create_launch(&harness, case.quote, case.base)?;
    assert_eq!(reversed.pool, case.pool);
    let reversed_snapshots = capture_accounts(
        &harness.rpc,
        &[
            reversed.launch,
            case.launch,
            case.pool,
            case.position,
            case.base.source,
            case.quote.source,
        ],
    )?;
    let pool_exists = send_wrapper_failure(
        &harness,
        initialize_pool_instruction(
            &harness,
            &reversed,
            InitArgs::default(),
            InitOverrides::default(),
        ),
    );
    assert_failure_has_logs(&pool_exists);
    assert_log_contains(
        &pool_exists,
        "canonical Meteora pool is already initialized",
    );
    assert_accounts_unchanged(&harness.rpc, &reversed_snapshots)?;
    assert_eq!(
        read_launch(&harness.rpc, &reversed.launch)?.status,
        LaunchStatus::Uninitialized
    );
    Ok(())
}

fn run_test_3_add_and_permanently_lock() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_wsol_case(&harness, MintKind::Legacy(31))?;
    initialize_case(&harness, &case)?;

    let base_donor = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.payer.pubkey(),
        &case.base.mint,
        &case.base.token_program,
    )?;
    token::mint_to(
        &harness.rpc,
        &harness.payer,
        &case.base.mint,
        &base_donor,
        &harness.payer,
        BASE_VAULT_TOKEN_DONATION,
        &case.base.token_program,
    )?;
    let wsol_donor = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.payer.pubkey(),
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    token::fund_and_sync_native_wsol(
        &harness.rpc,
        &harness.payer,
        &wsol_donor,
        WSOL_VAULT_TOKEN_DONATION,
    )?;
    assert_ne!(base_donor, case.base.source);
    assert_ne!(wsol_donor, case.quote.source);
    assert_ne!(base_donor, case.base_vault);
    assert_ne!(wsol_donor, case.quote_vault);

    let base_donor_before = token_amount(&harness.rpc, &base_donor)?;
    let wsol_donor_before = token::read_native_token_account(&harness.rpc, &wsol_donor)?
        .token
        .amount;
    token::transfer_raw_tokens(
        &harness.rpc,
        &harness.payer,
        &harness.payer,
        token::RawTokenTransfer {
            source: base_donor,
            mint: case.base.mint,
            destination: case.base_vault,
            amount: BASE_VAULT_TOKEN_DONATION,
            decimals: 6,
            token_program: case.base.token_program,
        },
    )?;
    token::transfer_raw_tokens(
        &harness.rpc,
        &harness.payer,
        &harness.payer,
        token::RawTokenTransfer {
            source: wsol_donor,
            mint: WSOL_MINT,
            destination: case.quote_vault,
            amount: WSOL_VAULT_TOKEN_DONATION,
            decimals: WSOL_DECIMALS,
            token_program: LEGACY_TOKEN_PROGRAM,
        },
    )?;
    assert_eq!(
        debit(base_donor_before, token_amount(&harness.rpc, &base_donor)?),
        BASE_VAULT_TOKEN_DONATION
    );
    assert_eq!(
        debit(
            wsol_donor_before,
            token::read_native_token_account(&harness.rpc, &wsol_donor)?
                .token
                .amount
        ),
        WSOL_VAULT_TOKEN_DONATION
    );

    token::donate_unsynchronized_lamports(
        &harness.rpc,
        &harness.payer,
        &case.quote.source,
        WSOL_SOURCE_LAMPORT_DONATION,
    )?;
    token::donate_unsynchronized_lamports(
        &harness.rpc,
        &harness.payer,
        &case.quote_vault,
        WSOL_VAULT_LAMPORT_DONATION,
    )?;

    let launch_before = read_launch(&harness.rpc, &case.launch)?;
    let pool_before = read_pool(&harness.rpc, &case.pool)?;
    let position_before = read_position(&harness.rpc, &case.position)?;
    let vault_surpluses_before = vault_surpluses(&harness, &case, &pool_before)?;
    assert_eq!(vault_surpluses_before.base, BASE_VAULT_TOKEN_DONATION);
    assert_eq!(vault_surpluses_before.quote, WSOL_VAULT_TOKEN_DONATION);
    let base_before = token_amount(&harness.rpc, &case.base.source)?;
    let quote_source_before = token::read_native_token_account(&harness.rpc, &case.quote.source)?;
    let quote_vault_before = token::read_native_token_account(&harness.rpc, &case.quote_vault)?;
    let quote_before = quote_source_before.token.amount;
    let authority_before = rpc::lamports(&harness.rpc, &harness.protocol_authority)?;
    assert_eq!(
        quote_source_before.unsynchronized_lamport_surplus,
        WSOL_SOURCE_LAMPORT_DONATION
    );
    assert_eq!(
        quote_vault_before.unsynchronized_lamport_surplus,
        WSOL_VAULT_LAMPORT_DONATION
    );
    assert_eq!(
        quote_vault_before.token.amount,
        pool_before.token_b_amount + pool_before.protocol_b_fee + WSOL_VAULT_TOKEN_DONATION
    );

    send_wrapper_instruction(
        &harness,
        add_and_lock_instruction(
            &harness,
            &case,
            ADD_LIQUIDITY_DELTA,
            MAX_ADD_TOKEN_DEBIT,
            MAX_ADD_TOKEN_DEBIT,
        ),
    )?;

    let launch_after = read_launch(&harness.rpc, &case.launch)?;
    let pool_after = read_pool(&harness.rpc, &case.pool)?;
    let position_after = read_position(&harness.rpc, &case.position)?;
    let actual_base_debit = debit(base_before, token_amount(&harness.rpc, &case.base.source)?);
    let quote_source_after = token::read_native_token_account(&harness.rpc, &case.quote.source)?;
    let quote_vault_after = token::read_native_token_account(&harness.rpc, &case.quote_vault)?;
    let actual_quote_debit = debit(quote_before, quote_source_after.token.amount);
    let vault_surpluses_after = vault_surpluses(&harness, &case, &pool_after)?;

    assert_active_launch_identity(&launch_after, &harness, &case);
    assert_eq!(launch_after.meteora_pool, launch_before.meteora_pool);
    assert_eq!(
        launch_after.meteora_position,
        launch_before.meteora_position
    );
    assert_eq!(
        launch_after.position_nft_mint,
        launch_before.position_nft_mint
    );
    assert_eq!(
        launch_after.position_nft_account,
        launch_before.position_nft_account
    );
    assert_eq!(
        launch_after.cumulative_base_deposited,
        launch_before.cumulative_base_deposited + actual_base_debit
    );
    assert_eq!(
        launch_after.cumulative_quote_deposited,
        launch_before.cumulative_quote_deposited + actual_quote_debit
    );
    assert_eq!(
        launch_after.cumulative_liquidity_locked,
        launch_before.cumulative_liquidity_locked + ADD_LIQUIDITY_DELTA
    );
    assert!(actual_base_debit <= MAX_ADD_TOKEN_DEBIT);
    assert!(actual_quote_debit <= MAX_ADD_TOKEN_DEBIT);
    assert_eq!(actual_base_debit, EXPECTED_ADD_TOKEN_DEBIT);
    assert_eq!(actual_quote_debit, EXPECTED_ADD_TOKEN_DEBIT);
    assert_eq!(
        pool_after.liquidity,
        pool_before.liquidity + ADD_LIQUIDITY_DELTA
    );
    assert_eq!(
        pool_after.permanent_lock_liquidity,
        pool_before.permanent_lock_liquidity + ADD_LIQUIDITY_DELTA
    );
    assert_eq!(pool_after.metrics.total_position, 1);
    assert_eq!(pool_after.token_a_mint, pool_before.token_a_mint);
    assert_eq!(pool_after.token_b_mint, WSOL_MINT);
    assert_eq!(pool_after.token_a_vault, pool_before.token_a_vault);
    assert_eq!(pool_after.token_b_vault, pool_before.token_b_vault);
    assert_eq!(position_after.pool, position_before.pool);
    assert_eq!(position_after.nft_mint, position_before.nft_mint);
    assert_eq!(position_before.unlocked_liquidity, 0);
    assert_fully_locked(
        &position_after,
        position_before.permanent_locked_liquidity + ADD_LIQUIDITY_DELTA,
    );
    assert_eq!(vault_surpluses_after, vault_surpluses_before);
    assert_eq!(
        quote_source_after.unsynchronized_lamport_surplus,
        quote_source_before.unsynchronized_lamport_surplus
    );
    assert_eq!(
        quote_vault_after.unsynchronized_lamport_surplus,
        quote_vault_before.unsynchronized_lamport_surplus
    );
    assert_eq!(
        quote_vault_after.token.amount,
        pool_after.token_b_amount + pool_after.protocol_b_fee + WSOL_VAULT_TOKEN_DONATION
    );
    assert_eq!(
        rpc::lamports(&harness.rpc, &harness.protocol_authority)?,
        authority_before
    );
    Ok(())
}

fn run_test_4_reject_canonical_account_substitution() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_case(&harness, MintKind::UnsupportedFixture, MintKind::Legacy(42))?;
    assert_eq!(case.base_badge, UNSUPPORTED_TOKEN_2022_BADGE);

    let substitutions = [
        (
            "pool",
            InitOverrides {
                pool: Some(wrong_address(201)),
                ..InitOverrides::default()
            },
        ),
        (
            "position",
            InitOverrides {
                position: Some(wrong_address(202)),
                ..InitOverrides::default()
            },
        ),
        (
            "position NFT mint",
            InitOverrides {
                position_nft_mint: Some(wrong_address(203)),
                ..InitOverrides::default()
            },
        ),
        (
            "position NFT account",
            InitOverrides {
                position_nft_account: Some(wrong_address(204)),
                ..InitOverrides::default()
            },
        ),
        (
            "source ATA",
            InitOverrides {
                base_source: Some(case.quote.source),
                ..InitOverrides::default()
            },
        ),
        (
            "token program",
            InitOverrides {
                base_token_program: Some(spl_token::ID),
                ..InitOverrides::default()
            },
        ),
        (
            "vault",
            InitOverrides {
                base_vault: Some(wrong_address(205)),
                ..InitOverrides::default()
            },
        ),
        (
            "required badge",
            InitOverrides {
                base_badge: Some(case.quote_badge),
                ..InitOverrides::default()
            },
        ),
    ];

    for (name, overrides) in substitutions {
        let snapshots = capture_accounts(
            &harness.rpc,
            &[
                case.launch,
                case.pool,
                case.position,
                case.position_nft_mint,
                case.position_nft_account,
                case.base.source,
                case.quote.source,
                case.base_vault,
                case.quote_vault,
            ],
        )?;
        let failure = send_wrapper_failure(
            &harness,
            initialize_pool_instruction(&harness, &case, InitArgs::default(), overrides),
        );
        assert!(
            !failure.logs.is_empty(),
            "{name} substitution failed without program logs: {}",
            failure.error
        );
        assert_accounts_unchanged(&harness.rpc, &snapshots)?;
        assert_eq!(
            read_launch(&harness.rpc, &case.launch)?.status,
            LaunchStatus::Uninitialized,
            "{name} substitution mutated Launch"
        );
        assert!(
            !rpc::account_exists(&harness.rpc, &case.pool)?,
            "{name} substitution created the canonical pool"
        );
    }

    initialize_case(&harness, &case)?;
    let launch = read_launch(&harness.rpc, &case.launch)?;
    assert_active_launch_identity(&launch, &harness, &case);
    assert_profile_kind(
        &launch,
        TokenProgramKind::Token2022,
        TokenProgramKind::Legacy,
    );
    assert!(launch.base_mint_profile.requires_badge);
    assert_ne!(launch.base_mint_profile.extension_flags, 0);
    assert_fully_locked(
        &read_position(&harness.rpc, &case.position)?,
        INITIAL_LOCKED_LIQUIDITY,
    );
    Ok(())
}

fn run_test_5_atomic_rollback() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_case(&harness, MintKind::Legacy(51), MintKind::Legacy(52))?;
    let init_snapshots = capture_accounts(
        &harness.rpc,
        &[
            case.launch,
            case.pool,
            case.position,
            case.position_nft_mint,
            case.position_nft_account,
            case.base.source,
            case.quote.source,
            case.base_vault,
            case.quote_vault,
            harness.protocol_authority,
        ],
    )?;
    let rent_failure = send_wrapper_failure(
        &harness,
        initialize_pool_instruction(
            &harness,
            &case,
            InitArgs {
                max_rent_debit_lamports: 1,
                ..InitArgs::default()
            },
            InitOverrides::default(),
        ),
    );
    assert_failure_has_logs(&rent_failure);
    assert_log_contains(&rent_failure, "rent debit exceeded");
    assert_accounts_unchanged(&harness.rpc, &init_snapshots)?;
    assert_eq!(
        read_launch(&harness.rpc, &case.launch)?.status,
        LaunchStatus::Uninitialized
    );
    assert!(!rpc::account_exists(&harness.rpc, &case.pool)?);
    assert!(!rpc::account_exists(&harness.rpc, &case.position)?);

    initialize_case(&harness, &case)?;
    let add_snapshots = capture_accounts(
        &harness.rpc,
        &[
            case.launch,
            case.pool,
            case.position,
            case.base.source,
            case.quote.source,
            case.base_vault,
            case.quote_vault,
        ],
    )?;
    let add_failure = send_wrapper_failure(
        &harness,
        add_and_lock_instruction(&harness, &case, ADD_LIQUIDITY_DELTA, 0, 0),
    );
    assert_failure_has_logs(&add_failure);
    assert_log_contains(&add_failure, "Exceeded slippage tolerance");
    assert_accounts_unchanged(&harness.rpc, &add_snapshots)?;
    assert_fully_locked(
        &read_position(&harness.rpc, &case.position)?,
        INITIAL_LOCKED_LIQUIDITY,
    );
    Ok(())
}

fn run_test_6_compounding_configuration_and_fee_behavior() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_case(&harness, MintKind::Legacy(61), MintKind::Legacy(62))?;
    initialize_case(&harness, &case)?;

    let pool_before = read_pool(&harness.rpc, &case.pool)?;
    let position_before = read_position(&harness.rpc, &case.position)?;
    alignment_liquidity::features::meteora::fee::validate_frozen_pool(
        &pool_before,
        alignment_liquidity::features::meteora::fee::FrozenPoolExpectations {
            creator: harness.protocol_authority,
            base_mint: case.base.mint,
            quote_mint: case.quote.mint,
            base_vault: case.base_vault,
            quote_vault: case.quote_vault,
            base_token_program: case.base.token_program,
            quote_token_program: case.quote.token_program,
            activation_point_floor: 0,
            activation_point_ceiling: u64::MAX,
        },
    )
    .map_err(|error| format!("frozen pool validation failed: {error}"))?;
    assert_eq!(pool_before.collect_fee_mode, 2);
    assert_eq!(pool_before.pool_fees.compounding_fee_bps, 10_000);
    assert_eq!(
        pool_before.pool_fees.base_fee.base_fee_info.data,
        alignment_liquidity::features::meteora::fee::fixed_base_fee_aligned_bytes()
    );
    assert_eq!(position_before.fee_a_pending, 0);
    assert_eq!(position_before.fee_b_pending, 0);

    let payer_base = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.payer.pubkey(),
        &case.base.mint,
        &case.base.token_program,
    )?;
    let payer_quote = token::create_associated_token_account(
        &harness.rpc,
        &harness.payer,
        &harness.payer.pubkey(),
        &case.quote.mint,
        &case.quote.token_program,
    )?;
    token::mint_to(
        &harness.rpc,
        &harness.payer,
        &case.base.mint,
        &payer_base,
        &harness.payer,
        10_000,
        &case.base.token_program,
    )?;
    let payer_base_before = token_amount(&harness.rpc, &payer_base)?;
    let payer_quote_before = token_amount(&harness.rpc, &payer_quote)?;
    let base_vault_before = token_amount(&harness.rpc, &case.base_vault)?;
    let quote_vault_before = token_amount(&harness.rpc, &case.quote_vault)?;

    transaction::send_transaction(
        &harness.rpc,
        &harness.payer,
        &[
            compute_budget_instruction(),
            swap_instruction(&harness, &case, payer_base, payer_quote, 10_000),
        ],
        &[],
    )?;

    let pool_after_swap = read_pool(&harness.rpc, &case.pool)?;
    let position_after_swap = read_position(&harness.rpc, &case.position)?;
    assert_eq!(
        debit(payer_base_before, token_amount(&harness.rpc, &payer_base)?),
        10_000
    );
    assert_eq!(
        token_amount(&harness.rpc, &payer_quote)? - payer_quote_before,
        9_875
    );
    assert_eq!(
        token_amount(&harness.rpc, &case.base_vault)? - base_vault_before,
        10_000
    );
    assert_eq!(
        quote_vault_before - token_amount(&harness.rpc, &case.quote_vault)?,
        9_875
    );
    assert_eq!(
        pool_after_swap.metrics.total_lp_b_fee - pool_before.metrics.total_lp_b_fee,
        20
    );
    assert_eq!(
        pool_after_swap.protocol_b_fee - pool_before.protocol_b_fee,
        5
    );
    assert_eq!(
        pool_after_swap.metrics.total_protocol_b_fee - pool_before.metrics.total_protocol_b_fee,
        5
    );
    assert_eq!(
        pool_after_swap.fee_b_per_liquidity,
        pool_before.fee_b_per_liquidity
    );
    assert_eq!(position_after_swap.fee_a_pending, 0);
    assert_eq!(position_after_swap.fee_b_pending, 0);
    assert_fully_locked(&position_after_swap, INITIAL_LOCKED_LIQUIDITY);
    assert_vault_coherence(&harness, &case, &pool_after_swap)?;

    let launch_before_add = read_launch(&harness.rpc, &case.launch)?;
    let base_source_before_add = token_amount(&harness.rpc, &case.base.source)?;
    let quote_source_before_add = token_amount(&harness.rpc, &case.quote.source)?;
    send_wrapper_instruction(
        &harness,
        add_and_lock_instruction(
            &harness,
            &case,
            ADD_LIQUIDITY_DELTA,
            MAX_ADD_TOKEN_DEBIT,
            MAX_ADD_TOKEN_DEBIT,
        ),
    )?;
    let launch_after_add = read_launch(&harness.rpc, &case.launch)?;
    let pool_after_add = read_pool(&harness.rpc, &case.pool)?;
    let position_after_add = read_position(&harness.rpc, &case.position)?;
    assert_eq!(
        launch_after_add.cumulative_base_deposited,
        launch_before_add.cumulative_base_deposited
            + debit(
                base_source_before_add,
                token_amount(&harness.rpc, &case.base.source)?
            )
    );
    assert_eq!(
        launch_after_add.cumulative_quote_deposited,
        launch_before_add.cumulative_quote_deposited
            + debit(
                quote_source_before_add,
                token_amount(&harness.rpc, &case.quote.source)?
            )
    );
    assert_eq!(
        pool_after_add.liquidity,
        pool_after_swap.liquidity + ADD_LIQUIDITY_DELTA
    );
    assert_eq!(
        pool_after_add.permanent_lock_liquidity,
        pool_after_swap.permanent_lock_liquidity + ADD_LIQUIDITY_DELTA
    );
    assert_fully_locked(
        &position_after_add,
        INITIAL_LOCKED_LIQUIDITY + ADD_LIQUIDITY_DELTA,
    );
    assert_eq!(position_after_add.fee_a_pending, 0);
    assert_eq!(position_after_add.fee_b_pending, 0);
    assert_vault_coherence(&harness, &case, &pool_after_add)?;
    Ok(())
}

fn run_test_7_permanent_liquidity_cannot_be_removed() -> SupportResult<()> {
    let harness = harness()?;
    let case = prepare_case(&harness, MintKind::Legacy(71), MintKind::Legacy(72))?;
    initialize_case(&harness, &case)?;
    let position_before = read_position(&harness.rpc, &case.position)?;
    assert_fully_locked(&position_before, INITIAL_LOCKED_LIQUIDITY);

    let snapshots = capture_accounts(
        &harness.rpc,
        &[
            case.launch,
            case.pool,
            case.position,
            case.base.source,
            case.quote.source,
            case.base_vault,
            case.quote_vault,
        ],
    )?;
    let blockhash = harness.rpc.get_latest_blockhash()?;
    let message = Message::new(
        &[
            compute_budget_instruction(),
            remove_liquidity_instruction(&harness, &case, 1),
        ],
        Some(&harness.payer.pubkey()),
    );
    let mut transaction = Transaction::new_unsigned(message);
    transaction.try_partial_sign(&[&harness.payer], blockhash)?;
    let simulation = harness.rpc.simulate_transaction(&transaction)?;
    let simulation_error = simulation
        .value
        .err
        .expect("removal simulation must fail for zero unlocked liquidity");
    let rendered_error = format!("{simulation_error:?}");
    let logs = simulation.value.logs.unwrap_or_default();
    assert!(
        rendered_error.contains("Custom(6023)")
            && logs
                .iter()
                .any(|line| line.contains("Insufficient liquidity")),
        "expected Meteora InsufficientLiquidity (6023), got {rendered_error}; logs:\n{}",
        logs.join("\n")
    );
    assert_accounts_unchanged(&harness.rpc, &snapshots)?;
    let position_after = read_position(&harness.rpc, &case.position)?;
    assert_eq!(position_after.unlocked_liquidity, 0);
    assert_eq!(
        position_after.permanent_locked_liquidity,
        position_before.permanent_locked_liquidity
    );
    Ok(())
}

#[test]
fn test_1_initialize_and_permanently_lock() {
    let _validator_guard = validator_guard();
    run_test_1_initialize_and_permanently_lock().unwrap();
}

#[test]
fn test_2_reject_duplicate_initialization() {
    let _validator_guard = validator_guard();
    run_test_2_reject_duplicate_initialization().unwrap();
}

#[test]
fn test_3_add_and_permanently_lock() {
    let _validator_guard = validator_guard();
    run_test_3_add_and_permanently_lock().unwrap();
}

#[test]
fn test_4_reject_canonical_account_substitution() {
    let _validator_guard = validator_guard();
    run_test_4_reject_canonical_account_substitution().unwrap();
}

#[test]
fn test_5_atomic_rollback() {
    let _validator_guard = validator_guard();
    run_test_5_atomic_rollback().unwrap();
}

#[test]
fn test_6_compounding_configuration_and_fee_behavior() {
    let _validator_guard = validator_guard();
    run_test_6_compounding_configuration_and_fee_behavior().unwrap();
}

#[test]
fn test_7_permanent_liquidity_cannot_be_removed() {
    let _validator_guard = validator_guard();
    run_test_7_permanent_liquidity_cannot_be_removed().unwrap();
}
