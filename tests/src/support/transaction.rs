use std::{
    error::Error,
    fmt,
    fs::OpenOptions,
    io::{self, Write},
    thread,
    time::Duration,
};

use serde_json::{json, Value};
use solana_client::{
    client_error::{ClientError, ClientErrorKind},
    rpc_request::{RpcError, RpcRequest, RpcResponseErrorData},
};
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use solana_transaction::Transaction;

use solana_client::rpc_client::RpcClient;

use super::{SupportError, SupportResult};

pub const TRANSACTION_SIZE_CEILING: u64 = 1_232;
const MIN_COMPUTE_HEADROOM_BPS: u64 = 1_000;
const MIN_SIZE_HEADROOM_BPS: u64 = 500;

#[derive(Debug)]
pub struct TransactionFailure {
    pub error: ClientError,
    pub logs: Vec<String>,
}

impl fmt::Display for TransactionFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "transaction failed: {}", self.error)?;
        if !self.logs.is_empty() {
            write!(formatter, "\n{}", self.logs.join("\n"))?;
        }
        Ok(())
    }
}

impl Error for TransactionFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TransactionShape {
    serialized_size: u64,
    static_account_count: u64,
    signer_count: u64,
    writable_account_count: u64,
    instruction_count: u64,
}

impl TransactionShape {
    fn from_transaction(transaction: &Transaction) -> SupportResult<Self> {
        let message = transaction.message();
        let signer_count = u64::from(message.header.num_required_signatures);
        let readonly_signed = u64::from(message.header.num_readonly_signed_accounts);
        let readonly_unsigned = u64::from(message.header.num_readonly_unsigned_accounts);
        let static_account_count = u64::try_from(message.account_keys.len())?;
        let writable_signed = signer_count
            .checked_sub(readonly_signed)
            .ok_or_else(|| io::Error::other("readonly signer count exceeds signer count"))?;
        let unsigned_count = static_account_count
            .checked_sub(signer_count)
            .ok_or_else(|| io::Error::other("signer count exceeds static account count"))?;
        let writable_unsigned = unsigned_count
            .checked_sub(readonly_unsigned)
            .ok_or_else(|| {
                io::Error::other("readonly unsigned count exceeds unsigned account count")
            })?;
        let signature_bytes = transaction
            .signatures
            .iter()
            .try_fold(0_u64, |total, signature| {
                total.checked_add(u64::try_from(signature.as_ref().len()).ok()?)
            })
            .ok_or_else(|| io::Error::other("signature-byte count overflow"))?;
        let signature_count_prefix =
            u64::try_from(short_vec_encoded_len(transaction.signatures.len()))?;
        let message_size = u64::try_from(message.serialize().len())?;
        let serialized_size = signature_count_prefix
            .checked_add(signature_bytes)
            .and_then(|size| size.checked_add(message_size))
            .ok_or_else(|| io::Error::other("serialized transaction size overflow"))?;

        Ok(Self {
            serialized_size,
            static_account_count,
            signer_count,
            writable_account_count: writable_signed
                .checked_add(writable_unsigned)
                .ok_or_else(|| io::Error::other("writable account count overflow"))?,
            instruction_count: u64::try_from(message.instructions.len())?,
        })
    }
}

fn short_vec_encoded_len(mut value: usize) -> usize {
    let mut bytes = 1;
    while value >= 128 {
        value >>= 7;
        bytes += 1;
    }
    bytes
}

fn headroom_bps(remaining: u64, ceiling: u64) -> SupportResult<u64> {
    if ceiling == 0 {
        return Err(io::Error::other("headroom ceiling must be positive").into());
    }
    let scaled = u128::from(remaining)
        .checked_mul(10_000)
        .ok_or_else(|| io::Error::other("headroom percentage overflow"))?;
    Ok(u64::try_from(scaled / u128::from(ceiling))?)
}

fn confirmed_transaction_record(rpc: &RpcClient, signature: &Signature) -> SupportResult<Value> {
    let params = json!([
        signature.to_string(),
        {
            "encoding": "json",
            "commitment": "confirmed",
            "maxSupportedTransactionVersion": 0
        }
    ]);
    for _ in 0..40 {
        let response: Value = rpc.send(RpcRequest::GetTransaction, params.clone())?;
        if response.pointer("/meta").is_some() {
            return Ok(response);
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err(io::Error::other(format!(
        "confirmed transaction {signature} record was unavailable"
    ))
    .into())
}

fn confirmed_compute_units(rpc: &RpcClient, signature: &Signature) -> SupportResult<(u64, u64)> {
    let response = confirmed_transaction_record(rpc, signature)?;
    let slot = confirmed_slot_from_record(&response)?;
    let compute_units = response
        .pointer("/meta/computeUnitsConsumed")
        .and_then(Value::as_u64)
        .ok_or_else(|| io::Error::other("confirmed transaction compute units are missing"))?;
    Ok((slot, compute_units))
}

fn confirmed_slot_from_record(response: &Value) -> SupportResult<u64> {
    response
        .pointer("/slot")
        .and_then(Value::as_u64)
        .ok_or_else(|| io::Error::other("confirmed transaction slot is missing").into())
}

pub fn confirmed_slot(rpc: &RpcClient, signature: &Signature) -> SupportResult<u64> {
    confirmed_slot_from_record(&confirmed_transaction_record(rpc, signature)?)
}

pub fn confirmed_log_messages(
    rpc: &RpcClient,
    signature: &Signature,
) -> SupportResult<Vec<String>> {
    let response = confirmed_transaction_record(rpc, signature)?;
    let log_messages = response
        .pointer("/meta/logMessages")
        .and_then(Value::as_array)
        .ok_or_else(|| io::Error::other("confirmed transaction log messages are missing"))?;
    log_messages
        .iter()
        .map(|message| {
            message
                .as_str()
                .map(ToOwned::to_owned)
                .ok_or_else(|| io::Error::other("confirmed transaction log message is not text"))
                .map_err(Into::into)
        })
        .collect()
}

fn metrics_enabled() -> bool {
    std::env::var("ALIGNMENT_PHASE7_METRICS").as_deref() == Ok("1")
}

pub fn send_transaction_with_metrics(
    rpc: &RpcClient,
    payer: &Keypair,
    instructions: &[Instruction],
    additional_signers: &[&dyn Signer],
    scenario: &'static str,
    requested_compute_units: u64,
    subject: Pubkey,
) -> SupportResult<Signature> {
    if !metrics_enabled() {
        return send_transaction(rpc, payer, instructions, additional_signers)
            .map_err(|error| Box::new(error) as SupportError);
    }
    if scenario.is_empty()
        || !scenario
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(io::Error::other("metric scenario must use lowercase snake case").into());
    }
    let fixture_profile = std::env::var("METEORA_FIXTURE_PROFILE")
        .map_err(|_| io::Error::other("METEORA_FIXTURE_PROFILE is required"))?;
    if fixture_profile != "source" && fixture_profile != "deployed" {
        return Err(io::Error::other("metric fixture profile must be source or deployed").into());
    }
    let metrics_path = std::env::var_os("ALIGNMENT_PHASE7_METRICS_FILE")
        .ok_or_else(|| io::Error::other("ALIGNMENT_PHASE7_METRICS_FILE is required"))?;
    let mut metrics_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(metrics_path)?;
    let program_id = instructions
        .last()
        .ok_or_else(|| io::Error::other("metric transaction requires an instruction"))?
        .program_id;

    let transaction = signed_transaction(rpc, payer, instructions, additional_signers)?;
    let shape = TransactionShape::from_transaction(&transaction)?;
    let signature = rpc
        .send_and_confirm_transaction(&transaction)
        .map_err(|error| TransactionFailure {
            logs: preflight_logs(&error),
            error,
        })?;
    let (slot, consumed_compute_units) = confirmed_compute_units(rpc, &signature)?;
    let remaining_compute_units = requested_compute_units
        .checked_sub(consumed_compute_units)
        .ok_or_else(|| io::Error::other("transaction exceeded requested compute units"))?;
    let remaining_bytes = TRANSACTION_SIZE_CEILING
        .checked_sub(shape.serialized_size)
        .ok_or_else(|| io::Error::other("transaction exceeded the runtime size ceiling"))?;
    let compute_headroom_bps = headroom_bps(remaining_compute_units, requested_compute_units)?;
    let size_headroom_bps = headroom_bps(remaining_bytes, TRANSACTION_SIZE_CEILING)?;
    let compute_headroom_passed = compute_headroom_bps >= MIN_COMPUTE_HEADROOM_BPS;
    let size_headroom_passed = size_headroom_bps >= MIN_SIZE_HEADROOM_BPS;
    let record = json!({
        "fixture_profile": fixture_profile,
        "scenario": scenario,
        "signature": signature.to_string(),
        "slot": slot,
        "program_id": program_id.to_string(),
        "subject": subject.to_string(),
        "requested_compute_units": requested_compute_units,
        "consumed_compute_units": consumed_compute_units,
        "remaining_compute_units": remaining_compute_units,
        "compute_headroom_bps": compute_headroom_bps,
        "compute_headroom_passed": compute_headroom_passed,
        "transaction_size": shape.serialized_size,
        "transaction_size_ceiling": TRANSACTION_SIZE_CEILING,
        "remaining_bytes": remaining_bytes,
        "size_headroom_bps": size_headroom_bps,
        "size_headroom_passed": size_headroom_passed,
        "headroom_passed": compute_headroom_passed && size_headroom_passed,
        "static_account_count": shape.static_account_count,
        "signer_count": shape.signer_count,
        "writable_account_count": shape.writable_account_count,
        "instruction_count": shape.instruction_count,
    });
    writeln!(metrics_file, "{record}")?;
    metrics_file.flush()?;
    println!("PHASE7_TRANSACTION_METRIC {record}");
    if !compute_headroom_passed {
        return Err(io::Error::other(format!(
            "{scenario} compute headroom is {compute_headroom_bps} BPS"
        ))
        .into());
    }
    if !size_headroom_passed {
        return Err(io::Error::other(format!(
            "{scenario} transaction-size headroom is {size_headroom_bps} BPS"
        ))
        .into());
    }

    Ok(signature)
}

pub fn preflight_logs(error: &ClientError) -> Vec<String> {
    match error.kind() {
        ClientErrorKind::RpcError(RpcError::RpcResponseError {
            data: RpcResponseErrorData::SendTransactionPreflightFailure(simulation),
            ..
        }) => simulation.logs.clone().unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn signed_transaction(
    rpc: &RpcClient,
    payer: &Keypair,
    instructions: &[Instruction],
    additional_signers: &[&dyn Signer],
) -> Result<Transaction, ClientError> {
    let blockhash = rpc.get_latest_blockhash()?;
    let payer_key = payer.pubkey();
    let mut signers: Vec<&dyn Signer> = vec![payer];
    for signer in additional_signers {
        let signer_key = signer.pubkey();
        if !signers
            .iter()
            .any(|existing| existing.pubkey() == signer_key)
        {
            signers.push(*signer);
        }
    }

    Ok(Transaction::new_signed_with_payer(
        instructions,
        Some(&payer_key),
        &signers[..],
        blockhash,
    ))
}

pub fn send_transaction(
    rpc: &RpcClient,
    payer: &Keypair,
    instructions: &[Instruction],
    additional_signers: &[&dyn Signer],
) -> Result<Signature, TransactionFailure> {
    let transaction =
        signed_transaction(rpc, payer, instructions, additional_signers).map_err(|error| {
            TransactionFailure {
                logs: preflight_logs(&error),
                error,
            }
        })?;
    rpc.send_and_confirm_transaction(&transaction)
        .map_err(|error| TransactionFailure {
            logs: preflight_logs(&error),
            error,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_vector_prefix_length_covers_boundaries() {
        assert_eq!(short_vec_encoded_len(0), 1);
        assert_eq!(short_vec_encoded_len(127), 1);
        assert_eq!(short_vec_encoded_len(128), 2);
        assert_eq!(short_vec_encoded_len(16_383), 2);
        assert_eq!(short_vec_encoded_len(16_384), 3);
    }

    #[test]
    fn headroom_basis_points_are_exact() {
        assert_eq!(headroom_bps(140_000, 1_400_000).unwrap(), 1_000);
        assert_eq!(headroom_bps(61, TRANSACTION_SIZE_CEILING).unwrap(), 495);
        assert_eq!(headroom_bps(62, TRANSACTION_SIZE_CEILING).unwrap(), 503);
        assert!(headroom_bps(1, 0).is_err());
    }
}
