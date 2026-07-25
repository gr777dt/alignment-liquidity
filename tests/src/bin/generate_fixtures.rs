use std::{
    env, fs,
    path::{Path, PathBuf},
};

use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use spl_token_2022::{
    extension::{
        BaseStateWithExtensions, BaseStateWithExtensionsMut, ExtensionType, PodStateWithExtensions,
        PodStateWithExtensionsMut,
    },
    pod::{PodAccount, PodCOption, PodMint},
    state::{Account as TokenAccount, AccountState},
};

const ALIGNMENT_LIQUIDITY_ID: Pubkey =
    solana_pubkey::pubkey!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");
const CP_AMM_ID: Pubkey = solana_pubkey::pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
const TOKEN_2022_ID: Pubkey = solana_pubkey::pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const PUMP_MINT: Pubkey = solana_pubkey::pubkey!("pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn");
const PUMP_MINT_DATA: &[u8; 474] = include_bytes!("../../fixtures/pump_mint.bin");
const PUMP_SOURCE_AMOUNT: u64 = 1_000_000_000_000;
const PUMP_DONOR_AMOUNT: u64 = 10_000_000_000;
const TOKEN_ACCOUNT_LAMPORTS: u64 = 2_500_000;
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

    let (config, _) = Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID);
    let (protocol_authority, _) = Pubkey::find_program_address(
        &[b"protocol_authority", config.as_ref()],
        &ALIGNMENT_LIQUIDITY_ID,
    );
    let pump_source = spl_associated_token_account::get_associated_token_address_with_program_id(
        &protocol_authority,
        &PUMP_MINT,
        &TOKEN_2022_ID,
    );
    let pump_donor = spl_associated_token_account::get_associated_token_address_with_program_id(
        &authority.pubkey(),
        &PUMP_MINT,
        &TOKEN_2022_ID,
    );
    let pump_source_data = pump_token_account_data(protocol_authority, PUMP_SOURCE_AMOUNT)?;
    let pump_donor_data = pump_token_account_data(authority.pubkey(), PUMP_DONOR_AMOUNT)?;

    write_account(
        &output.join("pump_protocol_authority_ata.json"),
        &pump_source,
        TOKEN_ACCOUNT_LAMPORTS,
        &pump_source_data,
        &TOKEN_2022_ID,
    )?;
    write_account(
        &output.join("pump_donor_ata.json"),
        &pump_donor,
        TOKEN_ACCOUNT_LAMPORTS,
        &pump_donor_data,
        &TOKEN_2022_ID,
    )?;

    println!("fixture authority: {}", authority.pubkey());
    println!("unsupported mint:  {}", mint.pubkey());
    println!("canonical badge:   {badge} (bump {bump})");
    println!("protocol config:   {config}");
    println!("protocol authority:{protocol_authority}");
    println!("PUMP source ATA:   {pump_source}");
    println!("PUMP donor ATA:    {pump_donor}");
    println!("output directory:  {}", output.display());
    Ok(())
}

fn pump_token_account_data(
    owner: Pubkey,
    amount: u64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mint = PodStateWithExtensions::<PodMint>::unpack(PUMP_MINT_DATA)?;
    let mint_extensions = mint.get_extension_types()?;
    if mint_extensions
        != [
            ExtensionType::TransferHook,
            ExtensionType::MetadataPointer,
            ExtensionType::TokenMetadata,
        ]
    {
        return Err("captured PUMP mint extension profile changed".into());
    }

    let required_extensions = ExtensionType::get_required_init_account_extensions(&mint_extensions);
    if required_extensions != [ExtensionType::TransferHookAccount] {
        return Err("captured PUMP mint requires an unexpected token-account profile".into());
    }
    let account_extensions = [
        ExtensionType::ImmutableOwner,
        ExtensionType::TransferHookAccount,
    ];
    let account_len =
        ExtensionType::try_calculate_account_len::<TokenAccount>(&account_extensions)?;
    let mut data = vec![0_u8; account_len];
    {
        let mut account = PodStateWithExtensionsMut::<PodAccount>::unpack_uninitialized(&mut data)?;
        account.base.mint = PUMP_MINT;
        account.base.owner = owner;
        account.base.amount = amount.into();
        account.base.delegate = PodCOption::none();
        account.base.state = AccountState::Initialized.into();
        account.base.is_native = PodCOption::none();
        account.base.delegated_amount = 0_u64.into();
        account.base.close_authority = PodCOption::none();
        for extension in account_extensions {
            account.init_account_extension_from_type(extension)?;
        }
        account.init_account_type()?;
    }
    Ok(data)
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
    use spl_token_2022::extension::{
        immutable_owner::ImmutableOwner, transfer_hook::TransferHookAccount,
    };

    #[test]
    fn pump_token_account_fixtures_use_the_captured_required_extensions() {
        let fixture_authority = Keypair::new_from_array(FIXTURE_AUTHORITY_SEED);
        for (owner, amount) in [
            (Pubkey::new_unique(), PUMP_SOURCE_AMOUNT),
            (fixture_authority.pubkey(), PUMP_DONOR_AMOUNT),
        ] {
            let data = pump_token_account_data(owner, amount).unwrap();
            let account = PodStateWithExtensions::<PodAccount>::unpack(&data).unwrap();

            assert_eq!(data.len(), 175);
            assert_eq!(account.base.mint, PUMP_MINT);
            assert_eq!(account.base.owner, owner);
            assert_eq!(u64::from(account.base.amount), amount);
            assert!(account.base.delegate.is_none());
            assert_eq!(account.base.state, AccountState::Initialized as u8);
            assert!(account.base.is_native.is_none());
            assert_eq!(u64::from(account.base.delegated_amount), 0);
            assert!(account.base.close_authority.is_none());
            assert_eq!(
                account.get_extension_types().unwrap(),
                [
                    ExtensionType::ImmutableOwner,
                    ExtensionType::TransferHookAccount,
                ]
            );
            account.get_extension::<ImmutableOwner>().unwrap();
            assert!(!bool::from(
                account
                    .get_extension::<TransferHookAccount>()
                    .unwrap()
                    .transferring
            ));
        }
    }

    #[test]
    fn pump_token_account_addresses_match_the_frozen_seed_model() {
        let authority = Keypair::new_from_array(FIXTURE_AUTHORITY_SEED);
        let (config, config_bump) =
            Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID);
        let (protocol_authority, protocol_authority_bump) = Pubkey::find_program_address(
            &[b"protocol_authority", config.as_ref()],
            &ALIGNMENT_LIQUIDITY_ID,
        );
        let source = spl_associated_token_account::get_associated_token_address_with_program_id(
            &protocol_authority,
            &PUMP_MINT,
            &TOKEN_2022_ID,
        );
        let donor = spl_associated_token_account::get_associated_token_address_with_program_id(
            &authority.pubkey(),
            &PUMP_MINT,
            &TOKEN_2022_ID,
        );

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
            solana_pubkey::pubkey!("2HB7kwBQR1jMUfSwtMBvZxHq4uhYPnKBvLvnfxvgTtcX")
        );
        assert_eq!(
            donor,
            solana_pubkey::pubkey!("AncirqJM62z6Zc4VDz227b4zu7PsAKwDPyQ8hHn1pGaV")
        );
    }
}
