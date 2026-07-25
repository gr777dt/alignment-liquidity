use std::{error::Error, fmt};

use solana_client::{
    client_error::{ClientError, ClientErrorKind},
    rpc_request::{RpcError, RpcResponseErrorData},
};
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_signature::Signature;
use solana_signer::Signer;
use solana_transaction::Transaction;

use solana_client::rpc_client::RpcClient;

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
