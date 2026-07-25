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
