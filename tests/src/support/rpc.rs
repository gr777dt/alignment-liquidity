use std::{
    thread,
    time::{Duration, Instant},
};

use solana_account::Account;
use solana_client::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use solana_pubkey::Pubkey;

use super::{SupportError, SupportResult};

pub fn client(url: impl Into<String>) -> RpcClient {
    RpcClient::new_with_commitment(url.into(), CommitmentConfig::confirmed())
}

pub fn wait_for_validator(url: &str, timeout: Duration) -> SupportResult<RpcClient> {
    let rpc = client(url);
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("validator readiness deadline overflow")?;
    let mut last_error = None;

    while Instant::now() < deadline {
        match rpc.get_health() {
            Ok(()) => return Ok(rpc),
            Err(error) => last_error = Some(error.to_string()),
        }
        thread::sleep(Duration::from_millis(200));
    }

    let detail = last_error.unwrap_or_else(|| "RPC never answered".to_owned());
    Err(format!("validator at {url} was not ready within {timeout:?}: {detail}").into())
}

pub fn account(rpc: &RpcClient, address: &Pubkey) -> SupportResult<Account> {
    rpc.get_account(address)
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn optional_account(rpc: &RpcClient, address: &Pubkey) -> SupportResult<Option<Account>> {
    rpc.get_account_with_commitment(address, CommitmentConfig::confirmed())
        .map(|response| response.value)
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn account_exists(rpc: &RpcClient, address: &Pubkey) -> SupportResult<bool> {
    optional_account(rpc, address).map(|account| account.is_some())
}

pub fn lamports(rpc: &RpcClient, address: &Pubkey) -> SupportResult<u64> {
    rpc.get_balance(address)
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn token_amount(rpc: &RpcClient, token_account: &Pubkey) -> SupportResult<u64> {
    let ui_amount = rpc
        .get_token_account_balance(token_account)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    ui_amount
        .amount
        .parse()
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn request_airdrop(rpc: &RpcClient, recipient: &Pubkey, lamports: u64) -> SupportResult<()> {
    let signature = rpc
        .request_airdrop(recipient, lamports)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(10))
        .ok_or("airdrop confirmation deadline overflow")?;
    while Instant::now() < deadline {
        if rpc
            .confirm_transaction(&signature)
            .map_err(|error| -> SupportError { Box::new(error) })?
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(format!("airdrop {signature} was not confirmed within 10 seconds").into())
}
