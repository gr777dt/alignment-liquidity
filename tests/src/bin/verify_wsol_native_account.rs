use std::{error::Error, path::PathBuf, time::Duration};

use alignment_liquidity_tests::support::{
    constants::{
        LEGACY_TOKEN_PROGRAM, PROTOCOL_AUTHORITY, PROTOCOL_AUTHORITY_WSOL_ATA, WSOL_BADGE_SENTINEL,
        WSOL_DECIMALS, WSOL_MINT,
    },
    pda, rpc, token,
    transaction::send_transaction,
};
use anchor_lang::solana_program::program_pack::Pack;
use sha2::{Digest, Sha256};
use solana_keypair::read_keypair_file;
use solana_signer::Signer;
use solana_system_interface::instruction as system_instruction;
use spl_token::state::Mint;

const DEFAULT_RPC_URL: &str = "http://127.0.0.1:18899";
const AIRDROP_LAMPORTS: u64 = 5_000_000_000;
const INITIAL_SYNCED_LAMPORTS: u64 = 20_000_000;
const UNSYNCHRONIZED_SURPLUS_LAMPORTS: u64 = 777_777;
const TRANSFER_LAMPORTS: u64 = 3_000_000;
const EXPECTED_MINT_DATA_SHA256: &str =
    "b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3";

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let wallet_path = PathBuf::from(std::env::var("ANCHOR_WALLET")?);
    let rpc_url =
        std::env::var("LOCAL_VALIDATOR_RPC_URL").unwrap_or_else(|_| DEFAULT_RPC_URL.to_owned());
    let payer = read_keypair_file(&wallet_path)
        .map_err(|error| format!("failed to read {}: {error}", wallet_path.display()))?;
    let rpc = rpc::wait_for_validator(&rpc_url, Duration::from_secs(20))?;
    rpc::request_airdrop(&rpc, &payer.pubkey(), AIRDROP_LAMPORTS)?;

    let native_mint_account = rpc::account(&rpc, &WSOL_MINT)?;
    if native_mint_account.owner != LEGACY_TOKEN_PROGRAM {
        return Err(format!(
            "native mint owner {} differs from {}",
            native_mint_account.owner, LEGACY_TOKEN_PROGRAM
        )
        .into());
    }
    if native_mint_account.data.len() != Mint::LEN {
        return Err(format!(
            "native mint length {} differs from {}",
            native_mint_account.data.len(),
            Mint::LEN
        )
        .into());
    }
    let mint = Mint::unpack(&native_mint_account.data)?;
    if mint.decimals != WSOL_DECIMALS
        || !mint.is_initialized
        || mint.supply != 0
        || mint.mint_authority.is_some()
        || mint.freeze_authority.is_some()
    {
        return Err("native mint profile differs from the frozen profile".into());
    }
    let mint_data_sha256 = sha256_hex(&native_mint_account.data);
    if mint_data_sha256 != EXPECTED_MINT_DATA_SHA256 {
        return Err(format!(
            "native mint data SHA-256 {mint_data_sha256} differs from {EXPECTED_MINT_DATA_SHA256}"
        )
        .into());
    }

    let (config, config_bump) = pda::protocol_config();
    let (protocol_authority, protocol_authority_bump) = pda::protocol_authority(&config);
    if protocol_authority != PROTOCOL_AUTHORITY {
        return Err("protocol-authority derivation changed".into());
    }
    let protocol_wsol = token::create_associated_token_account(
        &rpc,
        &payer,
        &protocol_authority,
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    if protocol_wsol != PROTOCOL_AUTHORITY_WSOL_ATA {
        return Err("protocol-authority WSOL ATA derivation changed".into());
    }

    let native_reserve =
        rpc.get_minimum_balance_for_rent_exemption(spl_token::state::Account::LEN)?;
    let initial = token::read_native_token_account(&rpc, &protocol_wsol)?;
    if initial.native_reserve != native_reserve
        || initial.token.amount != 0
        || initial.unsynchronized_lamport_surplus != 0
    {
        return Err("new protocol WSOL ATA has unexpected native state".into());
    }

    let fund_and_sync_signature = send_transaction(
        &rpc,
        &payer,
        &[
            system_instruction::transfer(&payer.pubkey(), &protocol_wsol, INITIAL_SYNCED_LAMPORTS),
            spl_token::instruction::sync_native(&LEGACY_TOKEN_PROGRAM, &protocol_wsol)?,
        ],
        &[],
    )?;
    let synchronized = token::read_native_token_account(&rpc, &protocol_wsol)?;
    if synchronized.token.amount != INITIAL_SYNCED_LAMPORTS
        || synchronized.native_reserve != native_reserve
        || synchronized.unsynchronized_lamport_surplus != 0
    {
        return Err("fund-and-sync result differs from the expected native state".into());
    }

    let surplus_signature = send_transaction(
        &rpc,
        &payer,
        &[system_instruction::transfer(
            &payer.pubkey(),
            &protocol_wsol,
            UNSYNCHRONIZED_SURPLUS_LAMPORTS,
        )],
        &[],
    )?;
    let with_surplus = token::read_native_token_account(&rpc, &protocol_wsol)?;
    if with_surplus.token.amount != INITIAL_SYNCED_LAMPORTS
        || with_surplus.unsynchronized_lamport_surplus != UNSYNCHRONIZED_SURPLUS_LAMPORTS
    {
        return Err("unsynchronized lamport surplus changed synchronized WSOL".into());
    }

    let donor_wsol = token::create_associated_token_account(
        &rpc,
        &payer,
        &payer.pubkey(),
        &WSOL_MINT,
        &LEGACY_TOKEN_PROGRAM,
    )?;
    let donor_fund_signature = send_transaction(
        &rpc,
        &payer,
        &[
            system_instruction::transfer(&payer.pubkey(), &donor_wsol, TRANSFER_LAMPORTS * 2),
            spl_token::instruction::sync_native(&LEGACY_TOKEN_PROGRAM, &donor_wsol)?,
        ],
        &[],
    )?;
    let before_transfer = token::read_native_token_account(&rpc, &protocol_wsol)?;
    let donor_before = token::read_native_token_account(&rpc, &donor_wsol)?;
    let transfer_signature = send_transaction(
        &rpc,
        &payer,
        &[spl_token::instruction::transfer_checked(
            &LEGACY_TOKEN_PROGRAM,
            &donor_wsol,
            &WSOL_MINT,
            &protocol_wsol,
            &payer.pubkey(),
            &[],
            TRANSFER_LAMPORTS,
            WSOL_DECIMALS,
        )?],
        &[],
    )?;
    let after_transfer = token::read_native_token_account(&rpc, &protocol_wsol)?;
    let donor_after = token::read_native_token_account(&rpc, &donor_wsol)?;
    if after_transfer.token.amount - before_transfer.token.amount != TRANSFER_LAMPORTS
        || after_transfer.lamports - before_transfer.lamports != TRANSFER_LAMPORTS
        || after_transfer.unsynchronized_lamport_surplus
            != before_transfer.unsynchronized_lamport_surplus
        || donor_before.token.amount - donor_after.token.amount != TRANSFER_LAMPORTS
        || donor_before.lamports - donor_after.lamports != TRANSFER_LAMPORTS
    {
        return Err("native token transfer did not preserve the frozen accounting model".into());
    }

    let sentinel_present = rpc::optional_account(&rpc, &WSOL_BADGE_SENTINEL)?.is_some();
    println!("rpc_url={rpc_url}");
    println!("wallet={}", wallet_path.display());
    println!("native_mint={WSOL_MINT}");
    println!("native_mint_owner={}", native_mint_account.owner);
    println!("native_mint_data_len={}", native_mint_account.data.len());
    println!("native_mint_data_sha256={mint_data_sha256}");
    println!("native_mint_decimals={}", mint.decimals);
    println!("config={config}");
    println!("config_bump={config_bump}");
    println!("protocol_authority={protocol_authority}");
    println!("protocol_authority_bump={protocol_authority_bump}");
    println!("protocol_authority_wsol_ata={protocol_wsol}");
    println!("wsol_badge_sentinel={WSOL_BADGE_SENTINEL}");
    println!("wsol_badge_sentinel_present={sentinel_present}");
    println!("native_reserve_lamports={native_reserve}");
    println!("fund_and_sync_signature={fund_and_sync_signature}");
    println!("surplus_signature={surplus_signature}");
    println!("donor_wsol_ata={donor_wsol}");
    println!("donor_fund_signature={donor_fund_signature}");
    println!("transfer_signature={transfer_signature}");
    println!(
        "synchronized_amount_after_transfer={}",
        after_transfer.token.amount
    );
    println!(
        "unsynchronized_surplus_after_transfer={}",
        after_transfer.unsynchronized_lamport_surplus
    );
    println!("native_wsol_runtime_proof=passed");
    Ok(())
}
