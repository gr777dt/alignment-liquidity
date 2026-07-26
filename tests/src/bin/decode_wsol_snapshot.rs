//! Validates and deterministically decodes a same-context WSOL mint/badge snapshot.

use std::{
    error::Error,
    fs,
    io::{Error as IoError, ErrorKind},
    path::PathBuf,
};

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solana_pubkey::{pubkey, Pubkey};
use spl_token::{
    solana_program::{program_option::COption, program_pack::Pack},
    state::Mint,
};

const ALIGNMENT_LIQUIDITY_ID: Pubkey = pubkey!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");
const CP_AMM_ID: Pubkey = pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
const WSOL_MINT: Pubkey = pubkey!("So11111111111111111111111111111111111111112");
const EXPECTED_CONFIG: Pubkey = pubkey!("522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a");
const EXPECTED_PROTOCOL_AUTHORITY: Pubkey = pubkey!("6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN");
const EXPECTED_PROTOCOL_WSOL_ATA: Pubkey = pubkey!("5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK");
const EXPECTED_WSOL_BADGE_SENTINEL: Pubkey =
    pubkey!("8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP");
const EXPECTED_MINT_DATA_SHA256: &str =
    "b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3";

#[derive(Debug, PartialEq, Eq)]
struct FrozenDerivations {
    config: Pubkey,
    config_bump: u8,
    protocol_authority: Pubkey,
    protocol_authority_bump: u8,
    protocol_wsol_ata: Pubkey,
    protocol_wsol_ata_bump: u8,
    wsol_badge_sentinel: Pubkey,
    wsol_badge_sentinel_bump: u8,
}

fn invalid_data(message: impl Into<String>) -> Box<dyn Error> {
    Box::new(IoError::new(ErrorKind::InvalidData, message.into()))
}

fn require(condition: bool, message: impl Into<String>) -> Result<(), Box<dyn Error>> {
    if condition {
        Ok(())
    } else {
        Err(invalid_data(message))
    }
}

fn required<'a>(value: &'a Value, pointer: &str) -> Result<&'a Value, Box<dyn Error>> {
    value
        .pointer(pointer)
        .ok_or_else(|| invalid_data(format!("missing JSON field at {pointer}")))
}

fn required_str<'a>(value: &'a Value, pointer: &str) -> Result<&'a str, Box<dyn Error>> {
    required(value, pointer)?
        .as_str()
        .ok_or_else(|| invalid_data(format!("expected string at {pointer}")))
}

fn required_u64(value: &Value, pointer: &str) -> Result<u64, Box<dyn Error>> {
    required(value, pointer)?
        .as_u64()
        .ok_or_else(|| invalid_data(format!("expected unsigned integer at {pointer}")))
}

fn required_bool(value: &Value, pointer: &str) -> Result<bool, Box<dyn Error>> {
    required(value, pointer)?
        .as_bool()
        .ok_or_else(|| invalid_data(format!("expected boolean at {pointer}")))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn derive_frozen_addresses() -> Result<FrozenDerivations, Box<dyn Error>> {
    let (config, config_bump) = Pubkey::find_program_address(&[b"config"], &ALIGNMENT_LIQUIDITY_ID);
    require(
        config == EXPECTED_CONFIG && config_bump == 248,
        "Config PDA or bump differs from the frozen value",
    )?;

    let (protocol_authority, protocol_authority_bump) = Pubkey::find_program_address(
        &[b"protocol_authority", config.as_ref()],
        &ALIGNMENT_LIQUIDITY_ID,
    );
    require(
        protocol_authority == EXPECTED_PROTOCOL_AUTHORITY && protocol_authority_bump == 255,
        "protocol-authority PDA or bump differs from the frozen value",
    )?;

    let protocol_wsol_ata =
        spl_associated_token_account::get_associated_token_address_with_program_id(
            &protocol_authority,
            &WSOL_MINT,
            &spl_token::ID,
        );
    let (derived_protocol_wsol_ata, protocol_wsol_ata_bump) = Pubkey::find_program_address(
        &[
            protocol_authority.as_ref(),
            spl_token::ID.as_ref(),
            WSOL_MINT.as_ref(),
        ],
        &spl_associated_token_account::ID,
    );
    require(
        protocol_wsol_ata == derived_protocol_wsol_ata
            && protocol_wsol_ata == EXPECTED_PROTOCOL_WSOL_ATA
            && protocol_wsol_ata_bump == 255,
        "canonical protocol-authority WSOL ATA or bump differs from the frozen value",
    )?;

    let (wsol_badge_sentinel, wsol_badge_sentinel_bump) =
        Pubkey::find_program_address(&[b"token_badge", WSOL_MINT.as_ref()], &CP_AMM_ID);
    require(
        wsol_badge_sentinel == EXPECTED_WSOL_BADGE_SENTINEL && wsol_badge_sentinel_bump == 255,
        "canonical WSOL badge sentinel or bump differs from the frozen value",
    )?;

    Ok(FrozenDerivations {
        config,
        config_bump,
        protocol_authority,
        protocol_authority_bump,
        protocol_wsol_ata,
        protocol_wsol_ata_bump,
        wsol_badge_sentinel,
        wsol_badge_sentinel_bump,
    })
}

fn decode_mint_data(data: &[u8]) -> Result<(Mint, String), Box<dyn Error>> {
    require(
        data.len() == Mint::LEN,
        format!(
            "WSOL mint data length is {}, expected {}",
            data.len(),
            Mint::LEN
        ),
    )?;
    let data_sha256 = sha256_hex(data);
    require(
        data_sha256 == EXPECTED_MINT_DATA_SHA256,
        format!("WSOL mint data SHA-256 is {data_sha256}, expected {EXPECTED_MINT_DATA_SHA256}"),
    )?;

    let mint = Mint::unpack(data)?;
    require(
        matches!(mint.mint_authority, COption::None),
        "WSOL mint authority must be None",
    )?;
    require(mint.supply == 0, "WSOL mint supply must be zero")?;
    require(mint.decimals == 9, "WSOL mint decimals must be nine")?;
    require(mint.is_initialized, "WSOL mint must be initialized")?;
    require(
        matches!(mint.freeze_authority, COption::None),
        "WSOL freeze authority must be None",
    )?;

    Ok((mint, data_sha256))
}

fn decode_snapshot(root: &Value) -> Result<Value, Box<dyn Error>> {
    require(
        required_str(root, "/jsonrpc")? == "2.0",
        "unexpected JSON-RPC version",
    )?;
    require(required_u64(root, "/id")? == 1, "unexpected JSON-RPC id")?;
    require(
        root.get("error").is_none() || root["error"].is_null(),
        "JSON-RPC response contains an error",
    )?;

    let slot = required_u64(root, "/result/context/slot")?;
    let api_version = required_str(root, "/result/context/apiVersion")?;
    let accounts = required(root, "/result/value")?
        .as_array()
        .ok_or_else(|| invalid_data("expected account array at /result/value"))?;
    require(
        accounts.len() == 2,
        format!(
            "same-context response contains {} accounts, expected two",
            accounts.len()
        ),
    )?;
    require(
        accounts[0].is_object(),
        "canonical WSOL mint account is absent",
    )?;
    require(
        accounts[1].is_null(),
        "canonical WSOL badge sentinel unexpectedly contains initialized account data",
    )?;

    let owner = required_str(root, "/result/value/0/owner")?;
    require(
        owner == spl_token::ID.to_string(),
        format!(
            "WSOL mint owner is {owner}, expected legacy SPL Token {}",
            spl_token::ID
        ),
    )?;
    require(
        !required_bool(root, "/result/value/0/executable")?,
        "WSOL mint account must be non-executable",
    )?;

    let lamports = required_u64(root, "/result/value/0/lamports")?;
    let rent_epoch = required_u64(root, "/result/value/0/rentEpoch")?;
    let space = required_u64(root, "/result/value/0/space")?;
    require(
        space == u64::try_from(Mint::LEN)?,
        format!("WSOL mint account space is {space}, expected {}", Mint::LEN),
    )?;

    let encoded_data = required_str(root, "/result/value/0/data/0")?;
    require(
        required_str(root, "/result/value/0/data/1")? == "base64",
        "WSOL mint account data encoding must be base64",
    )?;
    let raw_data = BASE64_STANDARD.decode(encoded_data)?;
    let (mint, data_sha256) = decode_mint_data(&raw_data)?;
    let derivations = derive_frozen_addresses()?;

    Ok(json!({
        "schemaVersion": 1,
        "rpc": {
            "endpointClass": "unauthenticated public Solana mainnet-beta JSON-RPC endpoint",
            "method": "getMultipleAccounts",
            "commitment": "finalized",
            "encoding": "base64",
            "oneResponseForBothAccounts": true,
            "context": {
                "apiVersion": api_version,
                "slot": slot
            }
        },
        "requestedAccounts": [
            WSOL_MINT.to_string(),
            derivations.wsol_badge_sentinel.to_string()
        ],
        "wsolMint": {
            "address": WSOL_MINT.to_string(),
            "accountIndex": 0,
            "owner": owner,
            "executable": false,
            "lamports": lamports.to_string(),
            "rentEpoch": rent_epoch.to_string(),
            "dataLength": raw_data.len(),
            "space": space,
            "rawDataBase64": encoded_data,
            "rawDataSha256": data_sha256,
            "profile": {
                "tokenProgram": spl_token::ID.to_string(),
                "layout": "legacy SPL Token Mint",
                "mintAuthority": Value::Null,
                "supply": mint.supply.to_string(),
                "decimals": mint.decimals,
                "initialized": mint.is_initialized,
                "freezeAuthority": Value::Null,
                "extensions": []
            }
        },
        "meteoraBadgeSentinel": {
            "address": derivations.wsol_badge_sentinel.to_string(),
            "accountIndex": 1,
            "program": CP_AMM_ID.to_string(),
            "seeds": ["token_badge", WSOL_MINT.to_string()],
            "bump": derivations.wsol_badge_sentinel_bump,
            "lookupResult": "absent",
            "account": Value::Null,
            "initializedBadgeDataRequired": false,
            "reason": "pinned Meteora mint validation accepts initialized legacy SPL Token mints before badge data"
        },
        "wrapperDerivations": {
            "program": ALIGNMENT_LIQUIDITY_ID.to_string(),
            "config": {
                "address": derivations.config.to_string(),
                "seeds": ["config"],
                "bump": derivations.config_bump
            },
            "protocolAuthority": {
                "address": derivations.protocol_authority.to_string(),
                "seeds": ["protocol_authority", derivations.config.to_string()],
                "bump": derivations.protocol_authority_bump
            },
            "canonicalProtocolWsolAta": {
                "address": derivations.protocol_wsol_ata.to_string(),
                "associatedTokenProgram": spl_associated_token_account::ID.to_string(),
                "seeds": [
                    derivations.protocol_authority.to_string(),
                    spl_token::ID.to_string(),
                    WSOL_MINT.to_string()
                ],
                "owner": derivations.protocol_authority.to_string(),
                "tokenProgram": spl_token::ID.to_string(),
                "mint": WSOL_MINT.to_string(),
                "bump": derivations.protocol_wsol_ata_bump
            }
        }
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    let response_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| invalid_data("usage: decode_wsol_snapshot <response.json>"))?;
    require(
        std::env::args_os().nth(2).is_none(),
        "usage: decode_wsol_snapshot <response.json>",
    )?;

    let response = fs::read_to_string(&response_path)?;
    let root: Value = serde_json::from_str(&response)?;
    let decoded = decode_snapshot(&root)?;
    println!("{}", serde_json::to_string_pretty(&decoded)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANONICAL_MINT_DATA_BASE64: &str =
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==";

    #[test]
    fn frozen_wsol_derivations_match_exact_addresses_and_bumps() {
        let derivations = derive_frozen_addresses().expect("frozen derivations");
        assert_eq!(
            derivations,
            FrozenDerivations {
                config: EXPECTED_CONFIG,
                config_bump: 248,
                protocol_authority: EXPECTED_PROTOCOL_AUTHORITY,
                protocol_authority_bump: 255,
                protocol_wsol_ata: EXPECTED_PROTOCOL_WSOL_ATA,
                protocol_wsol_ata_bump: 255,
                wsol_badge_sentinel: EXPECTED_WSOL_BADGE_SENTINEL,
                wsol_badge_sentinel_bump: 255,
            }
        );
    }

    #[test]
    fn pinned_spl_token_decodes_canonical_wsol_mint_profile() {
        let raw_data = BASE64_STANDARD
            .decode(CANONICAL_MINT_DATA_BASE64)
            .expect("canonical base64");
        let (mint, hash) = decode_mint_data(&raw_data).expect("canonical WSOL mint");

        assert_eq!(hash, EXPECTED_MINT_DATA_SHA256);
        assert_eq!(mint.mint_authority, COption::None);
        assert_eq!(mint.supply, 0);
        assert_eq!(mint.decimals, 9);
        assert!(mint.is_initialized);
        assert_eq!(mint.freeze_authority, COption::None);
    }
}
