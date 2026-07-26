use std::{path::PathBuf, time::Duration};

use alignment_liquidity::{
    accounts,
    features::{config::CONFIG_VERSION, launch::LAUNCH_VERSION},
    instruction, Launch, LaunchStatus, MintProfile, ProtocolConfig,
};
use alignment_liquidity_tests::support::{
    assertions::AccountSnapshot,
    constants::{
        ALIGNMENT_LIQUIDITY_ID, CP_AMM_ID, LEGACY_TOKEN_PROGRAM, LOCAL_RPC_URL,
        PROTOCOL_AUTHORITY_BUMP, PROTOCOL_CONFIG_BUMP, UPGRADEABLE_LOADER_ID, WRAPPER_PROGRAM_DATA,
        WRAPPER_PROGRAM_DATA_BUMP, WSOL_DECIMALS, WSOL_MINT,
    },
    instruction::{
        self as wrapper_instruction, InitializeConfigAccounts, InitializeLaunchAccounts,
    },
    pda, rpc, token,
    transaction::send_transaction,
    SupportResult,
};
use anchor_lang::{
    solana_program::bpf_loader_upgradeable::UpgradeableLoaderState, AccountDeserialize,
    InstructionData, ToAccountMetas,
};
use solana_client::rpc_client::RpcClient;
use solana_instruction::Instruction;
use solana_keypair::{read_keypair_file, Keypair};
use solana_pubkey::Pubkey;
use solana_signer::Signer;

const AIRDROP_LAMPORTS: u64 = 5_000_000_000;
const MIN_AUTHORITY_RESERVE_LAMPORTS: u64 = 500_000_000;
const BASE_DECIMALS: u8 = 6;
const IMMUTABLE_MODE_ENV: &str = "PHASE3_EXPECT_IMMUTABLE";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct UpgradeableProgramEvidence {
    program_data: Pubkey,
    deployment_slot: u64,
    upgrade_authority: Option<Pubkey>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct MeteoraAuthorityProofAccounts {
    config: Pubkey,
    launch: Pubkey,
    base_mint: Pubkey,
    base_source: Pubkey,
    quote_source: Pubkey,
    protocol_authority: Pubkey,
    pool: Pubkey,
    position_nft_mint: Pubkey,
    position_nft_account: Pubkey,
    position: Pubkey,
    base_vault: Pubkey,
    quote_vault: Pubkey,
    base_badge: Pubkey,
    quote_badge: Pubkey,
}

impl MeteoraAuthorityProofAccounts {
    fn canonical(
        config: Pubkey,
        launch: Pubkey,
        base_mint: Pubkey,
        base_source: Pubkey,
        quote_source: Pubkey,
    ) -> Self {
        let protocol_authority = pda::protocol_authority(&config).0;
        let pool = pda::customizable_pool(&base_mint, &WSOL_MINT).0;
        let position_nft_mint = pda::wrapper_position_mint(&launch).0;
        Self {
            config,
            launch,
            base_mint,
            base_source,
            quote_source,
            protocol_authority,
            pool,
            position_nft_mint,
            position_nft_account: pda::position_nft_account(&position_nft_mint).0,
            position: pda::position(&position_nft_mint).0,
            base_vault: pda::pool_vault(&base_mint, &pool).0,
            quote_vault: pda::pool_vault(&WSOL_MINT, &pool).0,
            base_badge: pda::token_badge(&base_mint).0,
            quote_badge: pda::token_badge(&WSOL_MINT).0,
        }
    }

    fn initialize_pool_instruction(self, operational_authority: Pubkey) -> Instruction {
        Instruction {
            program_id: ALIGNMENT_LIQUIDITY_ID,
            accounts: accounts::InitializeMeteoraCompoundingPool {
                config: self.config,
                operational_authority,
                launch: self.launch,
                base_mint: self.base_mint,
                quote_mint: WSOL_MINT,
                base_source: self.base_source,
                quote_source: self.quote_source,
                base_token_program: LEGACY_TOKEN_PROGRAM,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                protocol_authority: self.protocol_authority,
                meteora_program: CP_AMM_ID,
                meteora_pool_authority: pda::pool_authority().0,
                meteora_pool: self.pool,
                position_nft_mint: self.position_nft_mint,
                position_nft_account: self.position_nft_account,
                meteora_position: self.position,
                base_vault: self.base_vault,
                quote_vault: self.quote_vault,
                base_badge: self.base_badge,
                quote_badge: self.quote_badge,
                meteora_event_authority: pda::event_authority().0,
                token_2022_program: spl_token_2022::ID,
                system_program: anchor_lang::system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::InitializeMeteoraCompoundingPool {
                init_sqrt_price: 1_u128 << 64,
                initial_liquidity: (100_u128 << 64) + 1,
                max_base_debit: u64::MAX,
                max_quote_debit: u64::MAX,
                max_rent_debit_lamports: u64::MAX,
            }
            .data(),
        }
    }

    fn add_and_lock_instruction(
        self,
        operational_authority: Pubkey,
        position_nft_account: Pubkey,
        base_vault: Pubkey,
        quote_vault: Pubkey,
    ) -> Instruction {
        Instruction {
            program_id: ALIGNMENT_LIQUIDITY_ID,
            accounts: accounts::AddAndLockMeteoraLiquidity {
                config: self.config,
                operational_authority,
                launch: self.launch,
                base_mint: self.base_mint,
                quote_mint: WSOL_MINT,
                base_source: self.base_source,
                quote_source: self.quote_source,
                base_token_program: LEGACY_TOKEN_PROGRAM,
                quote_token_program: LEGACY_TOKEN_PROGRAM,
                protocol_authority: self.protocol_authority,
                meteora_program: CP_AMM_ID,
                meteora_pool: self.pool,
                meteora_position: self.position,
                position_nft_mint: self.position_nft_mint,
                // The Phase 3 proof intentionally stops at Config's authority
                // constraint. Distinct initialized token-account placeholders
                // keep every downstream typed slot deserializable without
                // triggering Anchor's duplicate-mutable-account guard. The
                // exact Unauthorized log proves no later semantic validation
                // or CPI was reached.
                position_nft_account,
                base_vault,
                quote_vault,
                base_badge: self.base_badge,
                quote_badge: self.quote_badge,
                meteora_event_authority: pda::event_authority().0,
            }
            .to_account_metas(None),
            data: instruction::AddAndLockMeteoraLiquidity {
                liquidity_delta: 1,
                max_base_debit: u64::MAX,
                max_quote_debit: u64::MAX,
            }
            .data(),
        }
    }
}

fn deterministic_keypair(tag: u8) -> Keypair {
    Keypair::new_from_array([tag; 32])
}

fn decode_loader_state(data: &[u8], label: &str) -> SupportResult<UpgradeableLoaderState> {
    let mut input = data;
    UpgradeableLoaderState::try_deserialize_unchecked(&mut input)
        .map_err(|error| format!("failed to decode {label} loader state: {error}").into())
}

fn inspect_upgradeable_program(
    rpc_client: &RpcClient,
    program: Pubkey,
    expected_program_data: Pubkey,
) -> SupportResult<UpgradeableProgramEvidence> {
    let program_account = rpc::account(rpc_client, &program)?;
    if program_account.owner != UPGRADEABLE_LOADER_ID || !program_account.executable {
        return Err(format!(
            "program {program} has owner {} and executable={}, expected upgradeable executable",
            program_account.owner, program_account.executable
        )
        .into());
    }
    if program_account.data.len() != UpgradeableLoaderState::size_of_program() {
        return Err(format!(
            "program {program} has {} loader bytes, expected {}",
            program_account.data.len(),
            UpgradeableLoaderState::size_of_program()
        )
        .into());
    }
    let linked_program_data = match decode_loader_state(&program_account.data, "Program")? {
        UpgradeableLoaderState::Program {
            programdata_address,
        } => programdata_address,
        other => {
            return Err(format!("program {program} has unexpected loader state {other:?}").into());
        }
    };
    if linked_program_data != expected_program_data {
        return Err(format!(
            "program {program} links to {linked_program_data}, expected {expected_program_data}"
        )
        .into());
    }

    let program_data_account = rpc::account(rpc_client, &expected_program_data)?;
    if program_data_account.owner != UPGRADEABLE_LOADER_ID || program_data_account.executable {
        return Err(format!(
            "ProgramData {expected_program_data} has owner {} and executable={}, expected non-executable upgradeable-loader ownership",
            program_data_account.owner, program_data_account.executable
        )
        .into());
    }
    if program_data_account.data.len() <= UpgradeableLoaderState::size_of_programdata_metadata() {
        return Err(
            format!("ProgramData {expected_program_data} has no deployed program bytes").into(),
        );
    }
    let (deployment_slot, upgrade_authority) =
        match decode_loader_state(&program_data_account.data, "ProgramData")? {
            UpgradeableLoaderState::ProgramData {
                slot,
                upgrade_authority_address,
            } => (slot, upgrade_authority_address),
            other => {
                return Err(format!(
                    "ProgramData {expected_program_data} has unexpected loader state {other:?}"
                )
                .into());
            }
        };

    Ok(UpgradeableProgramEvidence {
        program_data: expected_program_data,
        deployment_slot,
        upgrade_authority,
    })
}

fn read_anchor_account<T: AccountDeserialize>(
    rpc_client: &RpcClient,
    address: &Pubkey,
    label: &str,
) -> SupportResult<T> {
    let account = rpc::account(rpc_client, address)?;
    let mut data = account.data.as_slice();
    T::try_deserialize(&mut data)
        .map_err(|error| format!("failed to deserialize {label} {address}: {error}").into())
}

fn require_absent(snapshot: &AccountSnapshot, label: &str) -> SupportResult<()> {
    if snapshot.account.is_some() {
        return Err(format!(
            "{label} {} already exists; use a fresh isolated validator ledger",
            snapshot.address
        )
        .into());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn expect_rejection(
    rpc_client: &RpcClient,
    payer: &Keypair,
    instruction: Instruction,
    additional_signers: &[&dyn Signer],
    unchanged: &AccountSnapshot,
    label: &str,
    expected_log: Option<&str>,
) -> SupportResult<()> {
    let failure = match send_transaction(rpc_client, payer, &[instruction], additional_signers) {
        Ok(signature) => {
            return Err(format!("{label} unexpectedly succeeded as {signature}").into());
        }
        Err(failure) => failure,
    };
    if failure.logs.is_empty() {
        return Err(format!("{label} failed without preflight program logs: {failure}").into());
    }
    if let Some(expected_log) = expected_log {
        if !failure.logs.iter().any(|line| line.contains(expected_log)) {
            return Err(format!(
                "{label} did not log {expected_log:?}: {}",
                failure.logs.join("\n")
            )
            .into());
        }
    }
    unchanged.assert_unchanged(rpc_client)?;
    println!("{label}=rejected");
    Ok(())
}

fn expect_operational_authority_rejection(
    rpc_client: &RpcClient,
    payer: &Keypair,
    instruction: Instruction,
    unrelated_signer: &Keypair,
    unchanged_accounts: &[&AccountSnapshot],
    label: &str,
) -> SupportResult<()> {
    let primary_snapshot = unchanged_accounts
        .first()
        .ok_or("authority rejection proof requires at least one account snapshot")?;
    expect_rejection(
        rpc_client,
        payer,
        instruction,
        &[unrelated_signer as &dyn Signer],
        primary_snapshot,
        label,
        Some("signer is not the configured operational authority"),
    )?;
    for snapshot in &unchanged_accounts[1..] {
        snapshot.assert_unchanged(rpc_client)?;
    }
    Ok(())
}

fn verify_config_state(
    rpc_client: &RpcClient,
    config_address: Pubkey,
    operational_authority: Pubkey,
) -> SupportResult<ProtocolConfig> {
    let config: ProtocolConfig =
        read_anchor_account(rpc_client, &config_address, "ProtocolConfig")?;
    if config.version != CONFIG_VERSION
        || config.operational_authority != operational_authority
        || config.min_authority_reserve_lamports != MIN_AUTHORITY_RESERVE_LAMPORTS
        || config.config_bump != PROTOCOL_CONFIG_BUMP
        || config.protocol_authority_bump != PROTOCOL_AUTHORITY_BUMP
    {
        return Err(
            format!("stored ProtocolConfig differs from the Phase 3 contract: {config:?}").into(),
        );
    }
    Ok(config)
}

fn verify_launch_state(
    rpc_client: &RpcClient,
    launch_address: Pubkey,
    base_mint: Pubkey,
) -> SupportResult<Launch> {
    let launch: Launch = read_anchor_account(rpc_client, &launch_address, "Launch")?;
    let (_, launch_bump) = pda::launch(&base_mint);
    let (_, position_nft_mint_bump) = pda::wrapper_position_mint(&launch_address);
    if launch.version != LAUNCH_VERSION
        || launch.status != LaunchStatus::Uninitialized
        || launch.config != pda::protocol_config().0
        || launch.base_mint != base_mint
        || launch.quote_mint != WSOL_MINT
        || launch.base_token_program != LEGACY_TOKEN_PROGRAM
        || launch.quote_token_program != LEGACY_TOKEN_PROGRAM
        || launch.base_decimals != BASE_DECIMALS
        || launch.quote_decimals != WSOL_DECIMALS
        || launch.base_mint_profile != MintProfile::legacy()
        || launch.quote_mint_profile != MintProfile::legacy()
        || launch.meteora_pool != Pubkey::default()
        || launch.meteora_position != Pubkey::default()
        || launch.position_nft_mint != Pubkey::default()
        || launch.position_nft_account != Pubkey::default()
        || launch.cumulative_base_deposited != 0
        || launch.cumulative_quote_deposited != 0
        || launch.cumulative_liquidity_locked != 0
        || launch.config_bump != PROTOCOL_CONFIG_BUMP
        || launch.launch_bump != launch_bump
        || launch.protocol_authority_bump != PROTOCOL_AUTHORITY_BUMP
        || launch.position_nft_mint_bump != position_nft_mint_bump
    {
        return Err(
            format!("stored Launch differs from the fixed-WSOL contract: {launch:?}").into(),
        );
    }
    Ok(launch)
}

fn main() -> SupportResult<()> {
    let wallet_path = PathBuf::from(std::env::var("ANCHOR_WALLET")?);
    let rpc_url =
        std::env::var("LOCAL_VALIDATOR_RPC_URL").unwrap_or_else(|_| LOCAL_RPC_URL.to_owned());
    let payer = read_keypair_file(&wallet_path)
        .map_err(|error| format!("failed to read {}: {error}", wallet_path.display()))?;
    let rpc_client = rpc::wait_for_validator(&rpc_url, Duration::from_secs(30))?;
    rpc::request_airdrop(&rpc_client, &payer.pubkey(), AIRDROP_LAMPORTS)?;

    let (derived_wrapper_program_data, wrapper_program_data_bump) = pda::wrapper_program_data();
    if derived_wrapper_program_data != WRAPPER_PROGRAM_DATA
        || wrapper_program_data_bump != WRAPPER_PROGRAM_DATA_BUMP
    {
        return Err(
            "wrapper ProgramData derivation differs from the frozen address and bump".into(),
        );
    }
    let wrapper_evidence =
        inspect_upgradeable_program(&rpc_client, ALIGNMENT_LIQUIDITY_ID, WRAPPER_PROGRAM_DATA)?;
    let (config_address, _) = pda::protocol_config();
    let config_absent = AccountSnapshot::capture(&rpc_client, config_address)?;
    require_absent(&config_absent, "Config")?;

    if std::env::var_os(IMMUTABLE_MODE_ENV).is_some() {
        if wrapper_evidence.upgrade_authority.is_some() {
            return Err(format!(
                "{IMMUTABLE_MODE_ENV} requires immutable ProgramData, found {:?}",
                wrapper_evidence.upgrade_authority
            )
            .into());
        }
        expect_rejection(
            &rpc_client,
            &payer,
            wrapper_instruction::initialize_config(
                InitializeConfigAccounts::canonical(payer.pubkey()),
                MIN_AUTHORITY_RESERVE_LAMPORTS,
                payer.pubkey(),
            ),
            &[],
            &config_absent,
            "immutable_program_data",
            Some("wrapper ProgramData has no upgrade authority"),
        )?;
        println!("rpc_url={rpc_url}");
        println!("wrapper_program={ALIGNMENT_LIQUIDITY_ID}");
        println!("wrapper_program_data={WRAPPER_PROGRAM_DATA}");
        println!(
            "wrapper_deployment_slot={}",
            wrapper_evidence.deployment_slot
        );
        println!("PHASE3_IMMUTABLE_BOOTSTRAP_REJECTION_OK");
        return Ok(());
    }

    if wrapper_evidence.upgrade_authority != Some(payer.pubkey()) {
        return Err(format!(
            "wrapper upgrade authority {:?} differs from payer {}",
            wrapper_evidence.upgrade_authority,
            payer.pubkey()
        )
        .into());
    }

    let (meteora_program_data, _) =
        Pubkey::find_program_address(&[CP_AMM_ID.as_ref()], &UPGRADEABLE_LOADER_ID);
    let meteora_evidence =
        inspect_upgradeable_program(&rpc_client, CP_AMM_ID, meteora_program_data)?;

    let attacker = deterministic_keypair(231);
    rpc::request_airdrop(&rpc_client, &attacker.pubkey(), AIRDROP_LAMPORTS)?;

    let mut wrong_wrapper_accounts = InitializeConfigAccounts::canonical(payer.pubkey());
    wrong_wrapper_accounts.wrapper_program = CP_AMM_ID;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            wrong_wrapper_accounts,
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            payer.pubkey(),
        ),
        &[],
        &config_absent,
        "wrong_wrapper_program",
        Some("supplied wrapper program account is invalid"),
    )?;

    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            InitializeConfigAccounts::canonical(attacker.pubkey()),
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            payer.pubkey(),
        ),
        &[&attacker as &dyn Signer],
        &config_absent,
        "unrelated_bootstrap_signer",
        Some("bootstrap signer is not the current wrapper upgrade authority"),
    )?;

    let mut wrong_program_data_accounts = InitializeConfigAccounts::canonical(payer.pubkey());
    wrong_program_data_accounts.wrapper_program_data = anchor_lang::system_program::ID;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            wrong_program_data_accounts,
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            payer.pubkey(),
        ),
        &[],
        &config_absent,
        "wrong_program_data",
        Some("wrapper ProgramData account is not canonical"),
    )?;

    let mut foreign_program_data_accounts = InitializeConfigAccounts::canonical(payer.pubkey());
    foreign_program_data_accounts.wrapper_program_data = meteora_program_data;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            foreign_program_data_accounts,
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            payer.pubkey(),
        ),
        &[],
        &config_absent,
        "foreign_program_data",
        Some("wrapper ProgramData account is not canonical"),
    )?;

    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            InitializeConfigAccounts::canonical(payer.pubkey()),
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            Pubkey::default(),
        ),
        &[],
        &config_absent,
        "default_operational_authority",
        Some("operational authority must not be the default public key"),
    )?;

    let operational_authority = deterministic_keypair(232);
    rpc::request_airdrop(
        &rpc_client,
        &operational_authority.pubkey(),
        AIRDROP_LAMPORTS,
    )?;
    let config_signature = send_transaction(
        &rpc_client,
        &payer,
        &[wrapper_instruction::initialize_config(
            InitializeConfigAccounts::canonical(payer.pubkey()),
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            operational_authority.pubkey(),
        )],
        &[],
    )?;
    verify_config_state(&rpc_client, config_address, operational_authority.pubkey())?;

    let config_initialized = AccountSnapshot::capture(&rpc_client, config_address)?;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_config(
            InitializeConfigAccounts::canonical(payer.pubkey()),
            MIN_AUTHORITY_RESERVE_LAMPORTS,
            operational_authority.pubkey(),
        ),
        &[],
        &config_initialized,
        "duplicate_config",
        None,
    )?;

    let base_mint = deterministic_keypair(233);
    let non_wsol_quote_mint = deterministic_keypair(234);
    for (mint, decimals) in [
        (&base_mint, BASE_DECIMALS),
        (&non_wsol_quote_mint, WSOL_DECIMALS),
    ] {
        if rpc::optional_account(&rpc_client, &mint.pubkey())?.is_some() {
            return Err(format!(
                "deterministic mint {} already exists; use a fresh isolated validator ledger",
                mint.pubkey()
            )
            .into());
        }
        token::create_mint(
            &rpc_client,
            &payer,
            mint,
            &payer.pubkey(),
            None,
            decimals,
            &LEGACY_TOKEN_PROGRAM,
        )?;
    }

    let base_is_wsol_accounts = InitializeLaunchAccounts::canonical(
        operational_authority.pubkey(),
        WSOL_MINT,
        LEGACY_TOKEN_PROGRAM,
    );
    let base_is_wsol_absent = AccountSnapshot::capture(&rpc_client, base_is_wsol_accounts.launch)?;
    require_absent(&base_is_wsol_absent, "WSOL-as-base Launch")?;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_launch(base_is_wsol_accounts),
        &[&operational_authority as &dyn Signer],
        &base_is_wsol_absent,
        "base_equal_to_wsol",
        Some("base mint must differ from canonical WSOL"),
    )?;

    let valid_launch_accounts = InitializeLaunchAccounts::canonical(
        operational_authority.pubkey(),
        base_mint.pubkey(),
        LEGACY_TOKEN_PROGRAM,
    );
    let launch_absent = AccountSnapshot::capture(&rpc_client, valid_launch_accounts.launch)?;
    require_absent(&launch_absent, "base Launch")?;

    let mut unauthorized_launch_accounts = valid_launch_accounts;
    unauthorized_launch_accounts.operational_authority = attacker.pubkey();
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_launch(unauthorized_launch_accounts),
        &[&attacker as &dyn Signer],
        &launch_absent,
        "unauthorized_launch_registration",
        Some("signer is not the configured operational authority"),
    )?;

    let mut wrong_quote_accounts = valid_launch_accounts;
    wrong_quote_accounts.quote_mint = non_wsol_quote_mint.pubkey();
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_launch(wrong_quote_accounts),
        &[&operational_authority as &dyn Signer],
        &launch_absent,
        "non_wsol_quote",
        Some("supplied WSOL mint is not canonical"),
    )?;

    let mut wrong_quote_program_accounts = valid_launch_accounts;
    wrong_quote_program_accounts.quote_token_program = spl_token_2022::ID;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_launch(wrong_quote_program_accounts),
        &[&operational_authority as &dyn Signer],
        &launch_absent,
        "wrong_wsol_token_program",
        Some("supplied WSOL token program is not the legacy SPL Token program"),
    )?;

    let launch_signature = send_transaction(
        &rpc_client,
        &payer,
        &[wrapper_instruction::initialize_launch(
            valid_launch_accounts,
        )],
        &[&operational_authority as &dyn Signer],
    )?;
    verify_launch_state(
        &rpc_client,
        valid_launch_accounts.launch,
        base_mint.pubkey(),
    )?;

    let launch_initialized = AccountSnapshot::capture(&rpc_client, valid_launch_accounts.launch)?;
    expect_rejection(
        &rpc_client,
        &payer,
        wrapper_instruction::initialize_launch(valid_launch_accounts),
        &[&operational_authority as &dyn Signer],
        &launch_initialized,
        "duplicate_launch",
        None,
    )?;

    let protocol_authority = pda::protocol_authority(&config_address).0;
    let base_source = token::create_associated_token_account(
        &rpc_client,
        &payer,
        &protocol_authority,
        &base_mint.pubkey(),
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let quote_source = token::create_associated_token_account(
        &rpc_client,
        &payer,
        &protocol_authority,
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let position_nft_account_placeholder = token::create_associated_token_account(
        &rpc_client,
        &payer,
        &attacker.pubkey(),
        &base_mint.pubkey(),
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let base_vault_placeholder = token::create_associated_token_account(
        &rpc_client,
        &payer,
        &payer.pubkey(),
        &base_mint.pubkey(),
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let quote_vault_placeholder = token::create_associated_token_account(
        &rpc_client,
        &payer,
        &payer.pubkey(),
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let meteora_authority_accounts = MeteoraAuthorityProofAccounts::canonical(
        config_address,
        valid_launch_accounts.launch,
        base_mint.pubkey(),
        base_source,
        quote_source,
    );
    let config_before_unauthorized_meteora = AccountSnapshot::capture(&rpc_client, config_address)?;
    let launch_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, valid_launch_accounts.launch)?;
    let base_source_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, base_source)?;
    let quote_source_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, quote_source)?;
    let protocol_authority_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, protocol_authority)?;
    let pool_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.pool)?;
    let position_nft_mint_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.position_nft_mint)?;
    let position_nft_account_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.position_nft_account)?;
    let position_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.position)?;
    let base_vault_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.base_vault)?;
    let quote_vault_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, meteora_authority_accounts.quote_vault)?;
    let position_nft_placeholder_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, position_nft_account_placeholder)?;
    let base_vault_placeholder_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, base_vault_placeholder)?;
    let quote_vault_placeholder_before_unauthorized_meteora =
        AccountSnapshot::capture(&rpc_client, quote_vault_placeholder)?;
    let unchanged_meteora_accounts = [
        &config_before_unauthorized_meteora,
        &launch_before_unauthorized_meteora,
        &protocol_authority_before_unauthorized_meteora,
        &base_source_before_unauthorized_meteora,
        &quote_source_before_unauthorized_meteora,
        &pool_before_unauthorized_meteora,
        &position_nft_mint_before_unauthorized_meteora,
        &position_nft_account_before_unauthorized_meteora,
        &position_before_unauthorized_meteora,
        &base_vault_before_unauthorized_meteora,
        &quote_vault_before_unauthorized_meteora,
        &position_nft_placeholder_before_unauthorized_meteora,
        &base_vault_placeholder_before_unauthorized_meteora,
        &quote_vault_placeholder_before_unauthorized_meteora,
    ];

    expect_operational_authority_rejection(
        &rpc_client,
        &payer,
        meteora_authority_accounts.initialize_pool_instruction(attacker.pubkey()),
        &attacker,
        &unchanged_meteora_accounts,
        "unauthorized_meteora_initialization",
    )?;
    expect_operational_authority_rejection(
        &rpc_client,
        &payer,
        meteora_authority_accounts.add_and_lock_instruction(
            attacker.pubkey(),
            position_nft_account_placeholder,
            base_vault_placeholder,
            quote_vault_placeholder,
        ),
        &attacker,
        &unchanged_meteora_accounts,
        "unauthorized_meteora_add_and_lock",
    )?;

    let base_badge = pda::token_badge(&base_mint.pubkey()).0;
    println!("rpc_url={rpc_url}");
    println!("wallet={}", wallet_path.display());
    println!("bootstrap_authority={}", payer.pubkey());
    println!("operational_authority={}", operational_authority.pubkey());
    println!("wrapper_program={ALIGNMENT_LIQUIDITY_ID}");
    println!("wrapper_program_data={}", wrapper_evidence.program_data);
    println!(
        "wrapper_deployment_slot={}",
        wrapper_evidence.deployment_slot
    );
    println!("meteora_program={CP_AMM_ID}");
    println!("meteora_program_data={}", meteora_evidence.program_data);
    println!(
        "meteora_deployment_slot={}",
        meteora_evidence.deployment_slot
    );
    println!("config={config_address}");
    println!("protocol_authority={protocol_authority}");
    println!("config_signature={config_signature}");
    println!("base_mint={}", base_mint.pubkey());
    println!("base_badge={base_badge}");
    println!("quote_mint={WSOL_MINT}");
    println!("quote_token_program={LEGACY_TOKEN_PROGRAM}");
    println!("launch={}", valid_launch_accounts.launch);
    println!("launch_signature={launch_signature}");
    println!("PHASE3_BOOTSTRAP_WSOL_OK");
    Ok(())
}
