use solana_account::Account;
use solana_client::rpc_client::RpcClient;
use solana_pubkey::Pubkey;

use super::{rpc, transaction::TransactionFailure, SupportResult};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountSnapshot {
    pub address: Pubkey,
    pub account: Option<Account>,
}

impl AccountSnapshot {
    pub fn capture(rpc_client: &RpcClient, address: Pubkey) -> SupportResult<Self> {
        Ok(Self {
            address,
            account: rpc::optional_account(rpc_client, &address)?,
        })
    }

    pub fn assert_unchanged(&self, rpc_client: &RpcClient) -> SupportResult<()> {
        let current = rpc::optional_account(rpc_client, &self.address)?;
        if current != self.account {
            return Err(
                format!("account {} changed despite expected rollback", self.address).into(),
            );
        }
        Ok(())
    }
}

pub fn assert_log_contains(failure: &TransactionFailure, needle: &str) {
    assert!(
        failure.logs.iter().any(|line| line.contains(needle)),
        "expected a log containing {needle:?}; error: {}\nlogs:\n{}",
        failure.error,
        failure.logs.join("\n")
    );
}
