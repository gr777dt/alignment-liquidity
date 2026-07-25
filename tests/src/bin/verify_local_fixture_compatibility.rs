//! Reproduces the captured local fixture compatibility result.

use std::{error::Error, thread, time::Duration};

use anchor_lang::{solana_program::program_pack::Pack, InstructionData, ToAccountMetas};
use solana_client::{rpc_client::RpcClient, rpc_config::RpcSendTransactionConfig};
use solana_commitment_config::CommitmentConfig;
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::{read_keypair_file, Keypair};
use solana_message::Message;
use solana_pubkey::{pubkey, Pubkey};
use solana_signature::Signature;
use solana_signer::Signer;
use solana_system_interface::instruction as system_instruction;
use solana_transaction::Transaction;

const DEFAULT_RPC_URL: &str = "http://127.0.0.1:8899";
const CP_AMM_ID: Pubkey = pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
const POOL_AUTHORITY: Pubkey = pubkey!("HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC");
const EVENT_AUTHORITY: Pubkey = pubkey!("3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet");
const PUMP_MINT: Pubkey = pubkey!("pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn");
const PUMP_BADGE: Pubkey = pubkey!("J6ZTErt5Lg9wT5P9o7GDnSN9eQnbQ52gAbGqTJmMMey");
const SQRT_PRICE_ONE: u128 = 1_u128 << 64;
const INITIAL_LIQUIDITY: u128 = 1_000_000_u128 << 64;
const EXPECTED_SIMULATION_ERROR: &str =
    "Some(UiTransactionError(InstructionError(1, Custom(3007))))";
const EXPECTED_SUBMITTED_STATUS: &str = "Some(Err(InstructionError(1, Custom(3007))))";

fn send(
    rpc: &RpcClient,
    payer: &Keypair,
    instructions: &[Instruction],
    extra_signers: &[&Keypair],
) -> Result<Signature, Box<dyn Error>> {
    let mut signers = Vec::with_capacity(extra_signers.len() + 1);
    signers.push(payer);
    signers.extend_from_slice(extra_signers);
    let blockhash = rpc.get_latest_blockhash()?;
    let transaction = Transaction::new(
        &signers,
        Message::new(instructions, Some(&payer.pubkey())),
        blockhash,
    );
    Ok(rpc.send_and_confirm_transaction(&transaction)?)
}

fn pda(seeds: &[&[u8]]) -> Pubkey {
    Pubkey::find_program_address(seeds, &CP_AMM_ID).0
}

fn main() -> Result<(), Box<dyn Error>> {
    let wallet = std::env::var("ANCHOR_WALLET")?;
    let rpc_url =
        std::env::var("LOCAL_VALIDATOR_RPC_URL").unwrap_or_else(|_| DEFAULT_RPC_URL.to_string());
    let payer = read_keypair_file(wallet)
        .map_err(|error| format!("failed to read payer keypair: {error}"))?;
    let rpc = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());

    let mut validator_ready = false;
    for _ in 0..20 {
        if rpc.get_latest_blockhash().is_ok() {
            validator_ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    if !validator_ready {
        return Err("local validator did not become ready".into());
    }

    let cp_amm_program = rpc.get_account(&CP_AMM_ID)?;
    if !cp_amm_program.executable {
        return Err("captured dependency program account is not executable".into());
    }
    let pump_mint = rpc.get_account(&PUMP_MINT)?;
    if pump_mint.owner != spl_token_2022::ID {
        return Err("PUMP fixture owner does not match Token-2022".into());
    }
    if pump_mint.data.as_slice() != include_bytes!("../../fixtures/pump_mint.bin") {
        return Err("PUMP fixture data does not match the captured bytes".into());
    }
    if rpc.get_account(&PUMP_BADGE).is_ok() {
        return Err("canonical PUMP badge account is present in the local fixture".into());
    }

    let airdrop = rpc.request_airdrop(&payer.pubkey(), 20_000_000_000)?;
    let mut airdrop_confirmed = false;
    for _ in 0..40 {
        if rpc.confirm_transaction(&airdrop)? {
            airdrop_confirmed = true;
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    if !airdrop_confirmed {
        return Err("payer airdrop was not confirmed".into());
    }

    let base_mint = Keypair::new_from_array([111_u8; 32]);
    let mint_rent = rpc.get_minimum_balance_for_rent_exemption(spl_token::state::Mint::LEN)?;
    let create_mint = system_instruction::create_account(
        &payer.pubkey(),
        &base_mint.pubkey(),
        mint_rent,
        u64::try_from(spl_token::state::Mint::LEN)?,
        &spl_token::ID,
    );
    let initialize_mint = spl_token::instruction::initialize_mint2(
        &spl_token::ID,
        &base_mint.pubkey(),
        &payer.pubkey(),
        None,
        6,
    )?;
    send(&rpc, &payer, &[create_mint, initialize_mint], &[&base_mint])?;

    let base_source = spl_associated_token_account::get_associated_token_address_with_program_id(
        &payer.pubkey(),
        &base_mint.pubkey(),
        &spl_token::ID,
    );
    let pump_source = spl_associated_token_account::get_associated_token_address_with_program_id(
        &payer.pubkey(),
        &PUMP_MINT,
        &spl_token_2022::ID,
    );
    let create_base_source =
        spl_associated_token_account::instruction::create_associated_token_account(
            &payer.pubkey(),
            &payer.pubkey(),
            &base_mint.pubkey(),
            &spl_token::ID,
        );
    let create_pump_source =
        spl_associated_token_account::instruction::create_associated_token_account(
            &payer.pubkey(),
            &payer.pubkey(),
            &PUMP_MINT,
            &spl_token_2022::ID,
        );
    send(&rpc, &payer, &[create_base_source, create_pump_source], &[])?;
    let mint_base = spl_token::instruction::mint_to(
        &spl_token::ID,
        &base_mint.pubkey(),
        &base_source,
        &payer.pubkey(),
        &[],
        5_000_000,
    )?;
    send(&rpc, &payer, &[mint_base], &[])?;

    let position_nft_mint = Keypair::new_from_array([112_u8; 32]);
    let (max_mint, min_mint) = if base_mint.pubkey().to_bytes() > PUMP_MINT.to_bytes() {
        (base_mint.pubkey(), PUMP_MINT)
    } else {
        (PUMP_MINT, base_mint.pubkey())
    };
    let pool = pda(&[b"cpool", max_mint.as_ref(), min_mint.as_ref()]);
    let position_nft_account = pda(&[b"position_nft_account", position_nft_mint.pubkey().as_ref()]);
    let position = pda(&[b"position", position_nft_mint.pubkey().as_ref()]);
    let base_vault = pda(&[b"token_vault", base_mint.pubkey().as_ref(), pool.as_ref()]);
    let pump_vault = pda(&[b"token_vault", PUMP_MINT.as_ref(), pool.as_ref()]);
    let base_badge = pda(&[b"token_badge", base_mint.pubkey().as_ref()]);

    assert_eq!(pda(&[b"pool_authority"]), POOL_AUTHORITY);
    assert_eq!(pda(&[b"__event_authority"]), EVENT_AUTHORITY);
    assert_eq!(pda(&[b"token_badge", PUMP_MINT.as_ref()]), PUMP_BADGE);
    if rpc.get_account(&pool).is_ok() {
        return Err("pool account is present before the compatibility check".into());
    }

    let mut account_metas = cp_amm::accounts::InitializeCustomizablePoolCtx {
        creator: payer.pubkey(),
        position_nft_mint: position_nft_mint.pubkey(),
        position_nft_account,
        payer: payer.pubkey(),
        pool_authority: POOL_AUTHORITY,
        pool,
        position,
        token_a_mint: base_mint.pubkey(),
        token_b_mint: PUMP_MINT,
        token_a_vault: base_vault,
        token_b_vault: pump_vault,
        payer_token_a: base_source,
        payer_token_b: pump_source,
        token_a_program: spl_token::ID,
        token_b_program: spl_token_2022::ID,
        token_2022_program: spl_token_2022::ID,
        system_program: anchor_lang::system_program::ID,
        event_authority: EVENT_AUTHORITY,
        program: CP_AMM_ID,
    }
    .to_account_metas(None);
    account_metas.push(AccountMeta::new_readonly(base_badge, false));
    account_metas.push(AccountMeta::new_readonly(PUMP_BADGE, false));

    let initialize = Instruction {
        program_id: CP_AMM_ID,
        accounts: account_metas,
        data: cp_amm::instruction::InitializeCustomizablePool {
            params: alignment_liquidity::features::meteora::fee::fixed_initialize_parameters(
                SQRT_PRICE_ONE,
                INITIAL_LIQUIDITY,
            ),
        }
        .data(),
    };
    let blockhash = rpc.get_latest_blockhash()?;
    let transaction = Transaction::new(
        &[&payer, &position_nft_mint],
        Message::new(
            &[
                ComputeBudgetInstruction::set_compute_unit_limit(1_400_000),
                initialize,
            ],
            Some(&payer.pubkey()),
        ),
        blockhash,
    );

    let simulation = rpc.simulate_transaction(&transaction)?;
    let simulation_error = format!("{:?}", simulation.value.err);
    println!("simulation_signature={}", transaction.signatures[0]);
    println!("simulation_error={simulation_error}");
    for log in simulation.value.logs.unwrap_or_default() {
        println!("simulation_log={log}");
    }
    if simulation_error != EXPECTED_SIMULATION_ERROR {
        return Err(format!(
            "simulation result differs from the expected compatibility result: {simulation_error}"
        )
        .into());
    }

    let signature = rpc.send_transaction_with_config(
        &transaction,
        RpcSendTransactionConfig {
            skip_preflight: true,
            preflight_commitment: Some(CommitmentConfig::confirmed().commitment),
            ..RpcSendTransactionConfig::default()
        },
    )?;
    println!("submitted_signature={signature}");
    let mut final_status = None;
    for _ in 0..40 {
        final_status = rpc.get_signature_status(&signature)?;
        if final_status.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    let submitted_status = format!("{final_status:?}");
    println!("submitted_status={submitted_status}");
    if submitted_status != EXPECTED_SUBMITTED_STATUS {
        return Err(format!(
            "submitted result differs from the expected compatibility result: {submitted_status}"
        )
        .into());
    }
    println!("observed_result=custom_3007_badge_account_owner_requirement");

    if rpc.get_account(&pool).is_ok() {
        return Err("failed transaction left a pool account present".into());
    }
    println!("rollback_pool_absent=true");
    Ok(())
}
