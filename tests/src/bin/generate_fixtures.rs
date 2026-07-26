use std::{
    env, fs,
    path::{Path, PathBuf},
};

use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;

const ALIGNMENT_LIQUIDITY_ID: Pubkey =
    solana_pubkey::pubkey!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");
const CP_AMM_ID: Pubkey = solana_pubkey::pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
const TOKEN_2022_ID: Pubkey = solana_pubkey::pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const TOKEN_PROGRAM_ID: Pubkey =
    solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const WSOL_MINT: Pubkey = solana_pubkey::pubkey!("So11111111111111111111111111111111111111112");
const TOKEN_BADGE_DISCRIMINATOR: [u8; 8] = [116, 219, 204, 229, 249, 116, 255, 150];
const FIXTURE_AUTHORITY_SEED: [u8; 32] = [
    5, 19, 166, 192, 213, 53, 169, 67, 213, 221, 203, 152, 109, 138, 157, 190, 50, 245, 200, 144,
    109, 191, 111, 137, 23, 252, 135, 141, 110, 217, 149, 166,
];
const UNSUPPORTED_MINT_SEED: [u8; 32] = [
    255, 107, 213, 5, 248, 51, 229, 130, 45, 123, 90, 26, 231, 10, 70, 173, 193, 86, 103, 62, 13,
    251, 251, 146, 144, 30, 228, 16, 46, 200, 155, 11,
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("tests/fixtures"));
    fs::create_dir_all(&output)?;

    let authority = Keypair::new_from_array(FIXTURE_AUTHORITY_SEED);
    let mint = Keypair::new_from_array(UNSUPPORTED_MINT_SEED);
    let (badge, bump) =
        Pubkey::find_program_address(&[b"token_badge", mint.pubkey().as_ref()], &CP_AMM_ID);

    let mint_data =
        unsupported_mint_data(authority.pubkey().to_bytes(), authority.pubkey().to_bytes());
    let badge_data = badge_data(mint.pubkey().to_bytes());

    write_account(
        &output.join("unsupported_token_2022_mint.json"),
        &mint.pubkey(),
        2_296_800,
        &mint_data,
        &TOKEN_2022_ID,
    )?;
    write_account(
        &output.join("unsupported_token_2022_badge.json"),
        &badge,
        2_060_160,
        &badge_data,
        &CP_AMM_ID,
    )?;

    let (config, config_bump) = Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID);
    let (protocol_authority, protocol_authority_bump) = Pubkey::find_program_address(
        &[b"protocol_authority", config.as_ref()],
        &ALIGNMENT_LIQUIDITY_ID,
    );
    let wsol_source = spl_associated_token_account::get_associated_token_address_with_program_id(
        &protocol_authority,
        &WSOL_MINT,
        &TOKEN_PROGRAM_ID,
    );
    let (wsol_badge, wsol_badge_bump) =
        Pubkey::find_program_address(&[b"token_badge", WSOL_MINT.as_ref()], &CP_AMM_ID);

    println!("fixture authority: {}", authority.pubkey());
    println!("unsupported mint:  {}", mint.pubkey());
    println!("canonical badge:   {badge} (bump {bump})");
    println!("protocol config:   {config} (bump {config_bump})");
    println!("protocol authority:{protocol_authority} (bump {protocol_authority_bump})");
    println!("canonical WSOL ATA:{wsol_source}");
    println!("WSOL badge sentinel:{wsol_badge} (bump {wsol_badge_bump})");
    println!("output directory:  {}", output.display());
    Ok(())
}

fn unsupported_mint_data(mint_authority: [u8; 32], close_authority: [u8; 32]) -> [u8; 202] {
    let mut data = [0_u8; 202];
    data[0..4].copy_from_slice(&1_u32.to_le_bytes());
    data[4..36].copy_from_slice(&mint_authority);
    data[44] = 6;
    data[45] = 1;

    // Token-2022 pads an extended Mint through the legacy Account length.
    data[165] = 1; // AccountType::Mint
    data[166..168].copy_from_slice(&3_u16.to_le_bytes());
    data[168..170].copy_from_slice(&32_u16.to_le_bytes());
    data[170..202].copy_from_slice(&close_authority);
    data
}

fn badge_data(mint: [u8; 32]) -> [u8; 168] {
    let mut data = [0_u8; 168];
    data[..8].copy_from_slice(&TOKEN_BADGE_DISCRIMINATOR);
    data[8..40].copy_from_slice(&mint);
    data
}

fn write_account(
    path: &Path,
    pubkey: &Pubkey,
    lamports: u64,
    data: &[u8],
    owner: &Pubkey,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = format!(
        concat!(
            "{{\n",
            "  \"pubkey\": \"{}\",\n",
            "  \"account\": {{\n",
            "    \"lamports\": {},\n",
            "    \"data\": [\n",
            "      \"{}\",\n",
            "      \"base64\"\n",
            "    ],\n",
            "    \"owner\": \"{}\",\n",
            "    \"executable\": false,\n",
            "    \"rentEpoch\": 0,\n",
            "    \"space\": {}\n",
            "  }}\n",
            "}}\n"
        ),
        pubkey,
        lamports,
        base64(data),
        owner,
        data.len()
    );
    fs::write(path, json)?;
    Ok(())
}

fn base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);

    for chunk in input.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or_default();
        let third = chunk.get(2).copied().unwrap_or_default();
        let combined = (u32::from(first) << 16) | (u32::from(second) << 8) | u32::from(third);

        output.push(char::from(TABLE[((combined >> 18) & 0x3f) as usize]));
        output.push(char::from(TABLE[((combined >> 12) & 0x3f) as usize]));
        output.push(if chunk.len() > 1 {
            char::from(TABLE[((combined >> 6) & 0x3f) as usize])
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            char::from(TABLE[(combined & 0x3f) as usize])
        } else {
            '='
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use spl_token_2022::{
        extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions},
        state::Mint,
    };

    #[test]
    fn unsupported_base_fixture_matches_the_frozen_badge_required_profile() {
        let authority = Keypair::new_from_array(FIXTURE_AUTHORITY_SEED);
        let mint = Keypair::new_from_array(UNSUPPORTED_MINT_SEED);
        let mint_data =
            unsupported_mint_data(authority.pubkey().to_bytes(), authority.pubkey().to_bytes());
        let decoded = StateWithExtensions::<Mint>::unpack(&mint_data).unwrap();

        assert_eq!(mint_data.len(), 202);
        assert_eq!(decoded.base.decimals, 6);
        assert!(decoded.base.is_initialized);
        assert_eq!(
            decoded.get_extension_types().unwrap(),
            [ExtensionType::MintCloseAuthority]
        );

        let (badge, bump) =
            Pubkey::find_program_address(&[b"token_badge", mint.pubkey().as_ref()], &CP_AMM_ID);
        let badge_data = badge_data(mint.pubkey().to_bytes());
        assert_eq!(badge_data.len(), 168);
        assert_eq!(&badge_data[..8], TOKEN_BADGE_DISCRIMINATOR.as_slice());
        assert_eq!(&badge_data[8..40], mint.pubkey().as_ref());
        assert!(badge_data[40..].iter().all(|byte| *byte == 0));
        assert_eq!(bump, 255);
        assert_eq!(
            badge,
            solana_pubkey::pubkey!("DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf")
        );
    }

    #[test]
    fn canonical_wsol_addresses_match_the_frozen_seed_model() {
        let (config, config_bump) =
            Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID);
        let (protocol_authority, protocol_authority_bump) = Pubkey::find_program_address(
            &[b"protocol_authority", config.as_ref()],
            &ALIGNMENT_LIQUIDITY_ID,
        );
        let source = spl_associated_token_account::get_associated_token_address_with_program_id(
            &protocol_authority,
            &WSOL_MINT,
            &TOKEN_PROGRAM_ID,
        );
        let (sentinel, sentinel_bump) =
            Pubkey::find_program_address(&[b"token_badge", WSOL_MINT.as_ref()], &CP_AMM_ID);

        assert_eq!(config_bump, 248);
        assert_eq!(
            config,
            solana_pubkey::pubkey!("522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a")
        );
        assert_eq!(protocol_authority_bump, 255);
        assert_eq!(
            protocol_authority,
            solana_pubkey::pubkey!("6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN")
        );
        assert_eq!(
            source,
            solana_pubkey::pubkey!("5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK")
        );
        assert_eq!(sentinel_bump, 255);
        assert_eq!(
            sentinel,
            solana_pubkey::pubkey!("8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP")
        );
    }
}
