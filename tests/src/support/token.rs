use anchor_lang::solana_program::program_pack::Pack;
use solana_client::rpc_client::RpcClient;
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use solana_system_interface::instruction as system_instruction;

use super::{pda, transaction::send_transaction, SupportError, SupportResult};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TokenAccountView {
    pub mint: Pubkey,
    pub authority: Pubkey,
    pub amount: u64,
    pub state: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeTokenAccountView {
    pub token: TokenAccountView,
    pub native_reserve: u64,
    pub lamports: u64,
    pub unsynchronized_lamport_surplus: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawTokenTransfer {
    pub source: Pubkey,
    pub mint: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub decimals: u8,
    pub token_program: Pubkey,
}

pub fn decode_native_token_account(
    data: &[u8],
    lamports: u64,
    expected_native_reserve: u64,
) -> SupportResult<NativeTokenAccountView> {
    let account = spl_token::state::Account::unpack(data)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    if account.state != spl_token::state::AccountState::Initialized {
        return Err("native token account is not initialized".into());
    }
    let native_reserve = match account.is_native {
        anchor_lang::solana_program::program_option::COption::Some(reserve) => reserve,
        anchor_lang::solana_program::program_option::COption::None => {
            return Err("token account is not native".into());
        }
    };
    if native_reserve != expected_native_reserve {
        return Err(format!(
            "native token account reserve {native_reserve} differs from expected {expected_native_reserve}"
        )
        .into());
    }
    let synchronized_backing = native_reserve
        .checked_add(account.amount)
        .ok_or("native reserve plus amount overflow")?;
    let unsynchronized_lamport_surplus = lamports
        .checked_sub(synchronized_backing)
        .ok_or("native token account is underbacked")?;

    Ok(NativeTokenAccountView {
        token: TokenAccountView {
            mint: account.mint,
            authority: account.owner,
            amount: account.amount,
            state: account.state as u8,
        },
        native_reserve,
        lamports,
        unsynchronized_lamport_surplus,
    })
}

pub fn read_native_token_account(
    rpc: &RpcClient,
    address: &Pubkey,
) -> SupportResult<NativeTokenAccountView> {
    let account = rpc
        .get_account(address)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    if account.owner != spl_token::ID {
        return Err(format!(
            "native token account {address} has owner {}, expected {}",
            account.owner,
            spl_token::ID
        )
        .into());
    }
    let expected_native_reserve = rpc
        .get_minimum_balance_for_rent_exemption(spl_token::state::Account::LEN)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    decode_native_token_account(&account.data, account.lamports, expected_native_reserve)
}

pub fn read_token_account(
    rpc: &RpcClient,
    address: &Pubkey,
    token_program: &Pubkey,
) -> SupportResult<TokenAccountView> {
    let account = rpc
        .get_account(address)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    if account.owner != *token_program {
        return Err(format!(
            "token account {address} has owner {}, expected {token_program}",
            account.owner
        )
        .into());
    }
    if account.data.len() < spl_token::state::Account::LEN {
        return Err(format!(
            "token account {address} has {} data bytes, expected at least {}",
            account.data.len(),
            spl_token::state::Account::LEN
        )
        .into());
    }

    let mint = Pubkey::new_from_array(account.data[0..32].try_into()?);
    let authority = Pubkey::new_from_array(account.data[32..64].try_into()?);
    let amount = u64::from_le_bytes(account.data[64..72].try_into()?);
    let state = account.data[108];
    Ok(TokenAccountView {
        mint,
        authority,
        amount,
        state,
    })
}

pub fn create_mint(
    rpc: &RpcClient,
    payer: &Keypair,
    mint: &Keypair,
    mint_authority: &Pubkey,
    freeze_authority: Option<&Pubkey>,
    decimals: u8,
    token_program: &Pubkey,
) -> SupportResult<Signature> {
    let mint_len = if *token_program == spl_token::ID {
        spl_token::state::Mint::LEN
    } else if *token_program == spl_token_2022::ID {
        spl_token_2022::state::Mint::LEN
    } else {
        return Err(format!("unsupported token program {token_program}").into());
    };
    let rent = rpc
        .get_minimum_balance_for_rent_exemption(mint_len)
        .map_err(|error| -> SupportError { Box::new(error) })?;
    let create = system_instruction::create_account(
        &payer.pubkey(),
        &mint.pubkey(),
        rent,
        u64::try_from(mint_len)?,
        token_program,
    );
    let initialize = if *token_program == spl_token::ID {
        spl_token::instruction::initialize_mint2(
            token_program,
            &mint.pubkey(),
            mint_authority,
            freeze_authority,
            decimals,
        )?
    } else {
        spl_token_2022::instruction::initialize_mint2(
            token_program,
            &mint.pubkey(),
            mint_authority,
            freeze_authority,
            decimals,
        )?
    };

    send_transaction(rpc, payer, &[create, initialize], &[mint])
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn create_associated_token_account(
    rpc: &RpcClient,
    payer: &Keypair,
    owner: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> SupportResult<Pubkey> {
    let address = pda::associated_token_account(owner, mint, token_program);
    let instruction =
        spl_associated_token_account::instruction::create_associated_token_account_idempotent(
            &payer.pubkey(),
            owner,
            mint,
            token_program,
        );
    send_transaction(rpc, payer, &[instruction], &[])
        .map_err(|error| -> SupportError { Box::new(error) })?;
    Ok(address)
}

pub fn mint_to(
    rpc: &RpcClient,
    payer: &Keypair,
    mint: &Pubkey,
    destination: &Pubkey,
    mint_authority: &Keypair,
    amount: u64,
    token_program: &Pubkey,
) -> SupportResult<Signature> {
    let instruction = if *token_program == spl_token::ID {
        spl_token::instruction::mint_to(
            token_program,
            mint,
            destination,
            &mint_authority.pubkey(),
            &[],
            amount,
        )?
    } else if *token_program == spl_token_2022::ID {
        spl_token_2022::instruction::mint_to(
            token_program,
            mint,
            destination,
            &mint_authority.pubkey(),
            &[],
            amount,
        )?
    } else {
        return Err(format!("unsupported token program {token_program}").into());
    };

    send_transaction(rpc, payer, &[instruction], &[mint_authority as &dyn Signer])
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn transfer_raw_tokens(
    rpc: &RpcClient,
    payer: &Keypair,
    authority: &Keypair,
    transfer: RawTokenTransfer,
) -> SupportResult<Signature> {
    let instruction = if transfer.token_program == spl_token::ID {
        spl_token::instruction::transfer_checked(
            &transfer.token_program,
            &transfer.source,
            &transfer.mint,
            &transfer.destination,
            &authority.pubkey(),
            &[],
            transfer.amount,
            transfer.decimals,
        )?
    } else if transfer.token_program == spl_token_2022::ID {
        spl_token_2022::instruction::transfer_checked(
            &transfer.token_program,
            &transfer.source,
            &transfer.mint,
            &transfer.destination,
            &authority.pubkey(),
            &[],
            transfer.amount,
            transfer.decimals,
        )?
    } else {
        return Err(format!("unsupported token program {}", transfer.token_program).into());
    };

    send_transaction(rpc, payer, &[instruction], &[authority as &dyn Signer])
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn fund_and_sync_native_wsol(
    rpc: &RpcClient,
    payer: &Keypair,
    wsol_account: &Pubkey,
    lamports: u64,
) -> SupportResult<Signature> {
    let fund = system_instruction::transfer(&payer.pubkey(), wsol_account, lamports);
    let sync = spl_token::instruction::sync_native(&spl_token::ID, wsol_account)?;

    send_transaction(rpc, payer, &[fund, sync], &[])
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn sync_native_wsol(
    rpc: &RpcClient,
    payer: &Keypair,
    wsol_account: &Pubkey,
) -> SupportResult<Signature> {
    let instruction = spl_token::instruction::sync_native(&spl_token::ID, wsol_account)?;

    send_transaction(rpc, payer, &[instruction], &[])
        .map_err(|error| -> SupportError { Box::new(error) })
}

pub fn donate_unsynchronized_lamports(
    rpc: &RpcClient,
    payer: &Keypair,
    wsol_account: &Pubkey,
    lamports: u64,
) -> SupportResult<Signature> {
    let instruction = system_instruction::transfer(&payer.pubkey(), wsol_account, lamports);

    send_transaction(rpc, payer, &[instruction], &[])
        .map_err(|error| -> SupportError { Box::new(error) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::program_option::COption;
    use spl_token::state::{Account, AccountState};

    fn native_data(amount: u64, reserve: Option<u64>) -> [u8; Account::LEN] {
        let mut data = [0_u8; Account::LEN];
        Account::pack(
            Account {
                mint: spl_token::native_mint::ID,
                owner: Pubkey::new_unique(),
                amount,
                delegate: COption::None,
                state: AccountState::Initialized,
                is_native: reserve.map_or(COption::None, COption::Some),
                delegated_amount: 0,
                close_authority: COption::None,
            },
            &mut data,
        )
        .unwrap();
        data
    }

    #[test]
    fn native_account_backing_and_surplus_are_separate() {
        let reserve = 2_039_280;
        let amount = 10_000;
        let surplus = 777;
        let decoded = decode_native_token_account(
            &native_data(amount, Some(reserve)),
            reserve + amount + surplus,
            reserve,
        )
        .unwrap();
        assert_eq!(decoded.native_reserve, reserve);
        assert_eq!(decoded.token.amount, amount);
        assert_eq!(decoded.unsynchronized_lamport_surplus, surplus);
    }

    #[test]
    fn native_account_rejects_invalid_reserve() {
        let expected_reserve = 2_039_280;
        let encoded_reserve = expected_reserve + 1;
        let amount = 10_000;
        assert!(decode_native_token_account(
            &native_data(amount, Some(encoded_reserve)),
            encoded_reserve + amount,
            expected_reserve,
        )
        .is_err());
    }

    #[test]
    fn native_account_rejects_underbacking_and_non_native_state() {
        let reserve = 2_039_280;
        let amount = 10_000;
        assert!(decode_native_token_account(
            &native_data(amount, Some(reserve)),
            reserve + amount - 1,
            reserve,
        )
        .is_err());
        assert!(
            decode_native_token_account(&native_data(amount, None), reserve + amount, reserve,)
                .is_err()
        );
    }
}
