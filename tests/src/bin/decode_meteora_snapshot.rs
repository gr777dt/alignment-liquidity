use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
};

use anchor_lang::{
    solana_program::bpf_loader_upgradeable::{self, UpgradeableLoaderState},
    AccountDeserialize,
};
use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solana_pubkey::Pubkey;

const METEORA_PROGRAM: &str = "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG";
const RPC_ENDPOINT: &str = "https://api.mainnet-beta.solana.com";
const RPC_ENDPOINT_CLASS: &str = "unauthenticated public Solana mainnet-beta JSON-RPC endpoint";
const EXPECTED_CLI_VERSION_PREFIX: &str = "solana-cli 3.1.10 ";
const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

type BoxError = Box<dyn std::error::Error>;

#[derive(Debug)]
struct Arguments {
    request_path: PathBuf,
    response_path: PathBuf,
    program_show_path: PathBuf,
    cli_dump_path: PathBuf,
    cli_version_path: PathBuf,
    source_elf_path: PathBuf,
    elf_output_path: PathBuf,
    decoded_output_path: PathBuf,
    captured_at_utc: String,
}

#[derive(Debug)]
struct RpcAccount {
    lamports: u64,
    data: Vec<u8>,
    owner: String,
    executable: bool,
    rent_epoch: u64,
    space: usize,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("decode_meteora_snapshot: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), BoxError> {
    let arguments = parse_arguments()?;
    let request_bytes = fs::read(&arguments.request_path)?;
    let response_bytes = fs::read(&arguments.response_path)?;
    let program_show_bytes = fs::read(&arguments.program_show_path)?;
    let cli_dump = fs::read(&arguments.cli_dump_path)?;
    let cli_version_bytes = fs::read(&arguments.cli_version_path)?;
    let source_elf = fs::read(&arguments.source_elf_path)?;

    let request: Value = serde_json::from_slice(&request_bytes)?;
    let response: Value = serde_json::from_slice(&response_bytes)?;
    let program_show: Value = serde_json::from_slice(&program_show_bytes)?;
    let cli_version = std::str::from_utf8(&cli_version_bytes)?.trim();

    if !cli_version.starts_with(EXPECTED_CLI_VERSION_PREFIX)
        || !cli_version.contains("client:Agave")
    {
        return Err(invalid_data(format!(
            "CLI version is not the pinned Agave 3.1.10 build: {cli_version}"
        ))
        .into());
    }

    let program_id: Pubkey = METEORA_PROGRAM.parse()?;
    let loader_address = bpf_loader_upgradeable::ID.to_string();
    let loader_id: Pubkey = loader_address.parse()?;
    let (derived_programdata, programdata_bump) =
        Pubkey::find_program_address(&[program_id.as_ref()], &loader_id);
    let derived_programdata_string = derived_programdata.to_string();

    validate_request(&request, &derived_programdata_string)?;
    validate_response_identity(&request, &response)?;

    let result = required_field(&response, "result")?;
    let context = required_field(result, "context")?;
    let api_version = required_string(context, "apiVersion")?;
    let context_slot = required_u64(context, "slot")?;
    let account_values = required_field(result, "value")?
        .as_array()
        .ok_or_else(|| invalid_data("RPC result.value is not an array"))?;
    if account_values.len() != 2 {
        return Err(invalid_data(format!(
            "expected exactly two RPC accounts, received {}",
            account_values.len()
        ))
        .into());
    }

    let program = parse_rpc_account(
        account_values
            .first()
            .ok_or_else(|| invalid_data("missing program account"))?,
        "program",
    )?;
    let programdata = parse_rpc_account(
        account_values
            .get(1)
            .ok_or_else(|| invalid_data("missing ProgramData account"))?,
        "ProgramData",
    )?;

    validate_program_account_shape(&program, &loader_address)?;
    validate_programdata_account_shape(&programdata, &loader_address)?;

    let program_state = decode_loader_state(&program.data, "program")?;
    let linked_programdata = match program_state {
        UpgradeableLoaderState::Program {
            programdata_address,
        } => programdata_address.to_string(),
        other => {
            return Err(invalid_data(format!(
                "program account has unexpected loader state: {other:?}"
            ))
            .into());
        }
    };
    if linked_programdata != derived_programdata_string {
        return Err(invalid_data(format!(
            "program links to {linked_programdata}, canonical derivation is \
             {derived_programdata_string}"
        ))
        .into());
    }

    let programdata_state = decode_loader_state(&programdata.data, "ProgramData")?;
    let (deployment_slot, upgrade_authority) = match programdata_state {
        UpgradeableLoaderState::ProgramData {
            slot,
            upgrade_authority_address,
        } => (
            slot,
            upgrade_authority_address.map(|authority| authority.to_string()),
        ),
        other => {
            return Err(invalid_data(format!(
                "ProgramData account has unexpected loader state: {other:?}"
            ))
            .into());
        }
    };

    let metadata_length = UpgradeableLoaderState::size_of_programdata_metadata();
    let response_elf = programdata
        .data
        .get(metadata_length..)
        .ok_or_else(|| invalid_data("ProgramData is shorter than parsed loader metadata"))?;
    if !response_elf.starts_with(&ELF_MAGIC) {
        return Err(
            invalid_data("response-derived program bytes do not start with ELF magic").into(),
        );
    }
    if response_elf != cli_dump {
        return Err(invalid_data(
            "response-derived ELF is not byte-identical to the independent Agave CLI dump",
        )
        .into());
    }

    validate_program_show(
        &program_show,
        &loader_address,
        &derived_programdata_string,
        deployment_slot,
        upgrade_authority.as_deref(),
        response_elf.len(),
        programdata.lamports,
    )?;

    fs::write(&arguments.elf_output_path, response_elf)?;

    let response_elf_hash = sha256(response_elf);
    let source_elf_hash = sha256(&source_elf);
    let first_difference = first_differing_byte(&source_elf, response_elf);
    let size_delta = i64::try_from(response_elf.len())? - i64::try_from(source_elf.len())?;
    let program_discriminant = serialized_discriminant(&program.data)?;
    let programdata_discriminant = serialized_discriminant(&programdata.data)?;

    let decoded = json!({
        "capturedAtUtc": arguments.captured_at_utc,
        "decoder": {
            "binary": "tests/src/bin/decode_meteora_snapshot.rs",
            "loaderStateParser": "anchor-lang 1.0.2 UpgradeableLoaderState AccountDeserialize implementation",
            "metadataBoundary": "UpgradeableLoaderState::size_of_programdata_metadata()",
            "metadataLength": metadata_length,
            "usesParsedLoaderState": true
        },
        "rpc": {
            "endpoint": RPC_ENDPOINT,
            "endpointClass": RPC_ENDPOINT_CLASS,
            "method": "getMultipleAccounts",
            "commitment": "finalized",
            "encoding": "base64",
            "oneResponseForBothAccounts": true,
            "context": {
                "apiVersion": api_version,
                "slot": context_slot
            }
        },
        "program": {
            "address": METEORA_PROGRAM,
            "accountIndex": 0,
            "owner": program.owner,
            "executable": program.executable,
            "lamports": program.lamports.to_string(),
            "rentEpoch": program.rent_epoch.to_string(),
            "dataLength": program.data.len(),
            "space": program.space,
            "upgradeableLoaderState": "Program",
            "upgradeableLoaderStateDiscriminant": program_discriminant,
            "linkedProgramData": linked_programdata
        },
        "canonicalProgramData": {
            "address": derived_programdata_string,
            "derivation": "Pubkey::find_program_address([program_id], BPFLoaderUpgradeableProgramId)",
            "bump": programdata_bump,
            "decodedProgramLinkMatchesDerivedAddress": true
        },
        "programData": {
            "address": derived_programdata_string,
            "accountIndex": 1,
            "owner": programdata.owner,
            "executable": programdata.executable,
            "lamports": programdata.lamports.to_string(),
            "rentEpoch": programdata.rent_epoch.to_string(),
            "dataLength": programdata.data.len(),
            "space": programdata.space,
            "upgradeableLoaderState": "ProgramData",
            "upgradeableLoaderStateDiscriminant": programdata_discriminant,
            "deploymentSlot": deployment_slot.to_string(),
            "upgradeAuthority": upgrade_authority,
            "metadataLength": metadata_length
        },
        "elf": {
            "extractionMethod": "deserialize both UpgradeableLoader states with the pinned Anchor/Solana implementation; take ProgramData bytes after UpgradeableLoaderState::size_of_programdata_metadata(); validate ELF magic; write the remaining bytes unchanged",
            "path": display_path(&arguments.elf_output_path),
            "size": response_elf.len(),
            "sha256": response_elf_hash,
            "magicHex": "7f454c46"
        },
        "rawArtifacts": {
            "requestPath": display_path(&arguments.request_path),
            "requestBytes": request_bytes.len(),
            "requestSha256": sha256(&request_bytes),
            "responsePath": display_path(&arguments.response_path),
            "responseBytes": response_bytes.len(),
            "responseSha256": sha256(&response_bytes),
            "programAccountDataSha256": sha256(&program.data),
            "programDataAccountDataSha256": sha256(&programdata.data)
        },
        "independentCliCrossCheck": {
            "cli": cli_version,
            "commitment": "finalized",
            "programShowPath": display_path(&arguments.program_show_path),
            "programShowBytes": program_show_bytes.len(),
            "programShowSha256": sha256(&program_show_bytes),
            "cliVersionPath": display_path(&arguments.cli_version_path),
            "cliVersionSha256": sha256(&cli_version_bytes),
            "cliDumpPath": display_path(&arguments.cli_dump_path),
            "dumpSize": cli_dump.len(),
            "dumpSha256": sha256(&cli_dump),
            "byteIdenticalToResponseExtraction": true
        },
        "sourceFixture": {
            "path": display_path(&arguments.source_elf_path),
            "size": source_elf.len(),
            "sha256": source_elf_hash,
            "byteIdenticalToLiveElf": source_elf == response_elf,
            "firstDifferingByteOneBased": first_difference,
            "sizeDeltaLiveMinusSource": size_delta
        }
    });
    let mut decoded_bytes = serde_json::to_vec_pretty(&decoded)?;
    decoded_bytes.push(b'\n');
    fs::write(&arguments.decoded_output_path, &decoded_bytes)?;

    println!("context slot:      {context_slot}");
    println!("deployment slot:   {deployment_slot}");
    println!("ProgramData:       {derived_programdata}");
    println!(
        "upgrade authority: {}",
        upgrade_authority.as_deref().unwrap_or("none")
    );
    println!("deployed ELF:      {} bytes", response_elf.len());
    println!("deployed SHA-256:  {response_elf_hash}");
    println!("CLI byte match:    true");
    println!("source byte match: {}", source_elf == response_elf);
    Ok(())
}

fn parse_arguments() -> Result<Arguments, BoxError> {
    let mut request_path = None;
    let mut response_path = None;
    let mut program_show_path = None;
    let mut cli_dump_path = None;
    let mut cli_version_path = None;
    let mut source_elf_path = None;
    let mut elf_output_path = None;
    let mut decoded_output_path = None;
    let mut captured_at_utc = None;
    let mut arguments = env::args_os().skip(1);

    while let Some(flag) = arguments.next() {
        let flag = flag
            .into_string()
            .map_err(|_| invalid_input("argument flag is not valid UTF-8"))?;
        let value = arguments
            .next()
            .ok_or_else(|| invalid_input(format!("missing value for {flag}")))?;
        match flag.as_str() {
            "--request" => request_path = Some(PathBuf::from(value)),
            "--response" => response_path = Some(PathBuf::from(value)),
            "--program-show" => program_show_path = Some(PathBuf::from(value)),
            "--cli-dump" => cli_dump_path = Some(PathBuf::from(value)),
            "--cli-version-file" => cli_version_path = Some(PathBuf::from(value)),
            "--source-elf" => source_elf_path = Some(PathBuf::from(value)),
            "--elf-output" => elf_output_path = Some(PathBuf::from(value)),
            "--decoded-output" => decoded_output_path = Some(PathBuf::from(value)),
            "--captured-at-utc" => {
                captured_at_utc = Some(
                    value
                        .into_string()
                        .map_err(|_| invalid_input("capture timestamp is not valid UTF-8"))?,
                );
            }
            _ => return Err(invalid_input(format!("unknown argument: {flag}")).into()),
        }
    }

    Ok(Arguments {
        request_path: required_argument(request_path, "--request")?,
        response_path: required_argument(response_path, "--response")?,
        program_show_path: required_argument(program_show_path, "--program-show")?,
        cli_dump_path: required_argument(cli_dump_path, "--cli-dump")?,
        cli_version_path: required_argument(cli_version_path, "--cli-version-file")?,
        source_elf_path: required_argument(source_elf_path, "--source-elf")?,
        elf_output_path: required_argument(elf_output_path, "--elf-output")?,
        decoded_output_path: required_argument(decoded_output_path, "--decoded-output")?,
        captured_at_utc: required_argument(captured_at_utc, "--captured-at-utc")?,
    })
}

fn required_argument<T>(value: Option<T>, name: &str) -> Result<T, BoxError> {
    value.ok_or_else(|| invalid_input(format!("missing required argument {name}")).into())
}

fn validate_request(request: &Value, programdata: &str) -> Result<(), BoxError> {
    if required_string(request, "jsonrpc")? != "2.0"
        || required_string(request, "method")? != "getMultipleAccounts"
    {
        return Err(invalid_data("unexpected JSON-RPC request envelope").into());
    }

    let parameters = required_field(request, "params")?
        .as_array()
        .ok_or_else(|| invalid_data("request params is not an array"))?;
    if parameters.len() != 2 {
        return Err(invalid_data("request params must contain addresses and configuration").into());
    }
    let addresses = parameters[0]
        .as_array()
        .ok_or_else(|| invalid_data("request address list is not an array"))?;
    let expected_addresses = [METEORA_PROGRAM, programdata];
    if addresses.len() != expected_addresses.len()
        || addresses
            .iter()
            .zip(expected_addresses)
            .any(|(actual, expected)| actual.as_str() != Some(expected))
    {
        return Err(invalid_data(format!(
            "request must contain the canonical program and derived ProgramData in that order: \
             {expected_addresses:?}"
        ))
        .into());
    }

    let configuration = parameters
        .get(1)
        .ok_or_else(|| invalid_data("missing request configuration"))?;
    if required_string(configuration, "encoding")? != "base64"
        || required_string(configuration, "commitment")? != "finalized"
    {
        return Err(
            invalid_data("request must use base64 encoding and finalized commitment").into(),
        );
    }
    Ok(())
}

fn validate_response_identity(request: &Value, response: &Value) -> Result<(), BoxError> {
    if required_string(response, "jsonrpc")? != "2.0" {
        return Err(invalid_data("unexpected JSON-RPC response version").into());
    }
    if response.get("error").is_some() {
        return Err(invalid_data(format!("RPC returned an error: {}", response["error"])).into());
    }
    if request.get("id") != response.get("id") {
        return Err(invalid_data("request and response JSON-RPC IDs differ").into());
    }
    Ok(())
}

fn parse_rpc_account(value: &Value, label: &str) -> Result<RpcAccount, BoxError> {
    if value.is_null() {
        return Err(invalid_data(format!("{label} account is absent")).into());
    }
    let encoded_data = required_field(value, "data")?
        .as_array()
        .ok_or_else(|| invalid_data(format!("{label} data is not a JSON array")))?;
    if encoded_data.len() != 2 || encoded_data.get(1).and_then(Value::as_str) != Some("base64") {
        return Err(invalid_data(format!("{label} data is not base64 encoded")).into());
    }
    let encoded = encoded_data
        .first()
        .and_then(Value::as_str)
        .ok_or_else(|| invalid_data(format!("{label} base64 payload is missing")))?;
    let data = BASE64_STANDARD.decode(encoded)?;
    let space = usize::try_from(required_u64(value, "space")?)?;
    if data.len() != space {
        return Err(invalid_data(format!(
            "{label} decoded data length {} differs from RPC space {space}",
            data.len()
        ))
        .into());
    }

    Ok(RpcAccount {
        lamports: required_u64(value, "lamports")?,
        data,
        owner: required_string(value, "owner")?.to_owned(),
        executable: required_bool(value, "executable")?,
        rent_epoch: required_u64(value, "rentEpoch")?,
        space,
    })
}

fn validate_program_account_shape(account: &RpcAccount, loader: &str) -> Result<(), BoxError> {
    if account.owner != loader {
        return Err(invalid_data(format!(
            "program owner {} is not the upgradeable loader {loader}",
            account.owner
        ))
        .into());
    }
    if !account.executable {
        return Err(invalid_data("program account is not executable").into());
    }
    let expected_length = UpgradeableLoaderState::size_of_program();
    if account.data.len() != expected_length {
        return Err(invalid_data(format!(
            "program data length {} is not loader Program length {expected_length}",
            account.data.len()
        ))
        .into());
    }
    Ok(())
}

fn validate_programdata_account_shape(account: &RpcAccount, loader: &str) -> Result<(), BoxError> {
    if account.owner != loader {
        return Err(invalid_data(format!(
            "ProgramData owner {} is not the upgradeable loader {loader}",
            account.owner
        ))
        .into());
    }
    if account.executable {
        return Err(invalid_data("ProgramData account is executable").into());
    }
    if account.data.len() <= UpgradeableLoaderState::size_of_programdata_metadata() {
        return Err(invalid_data("ProgramData account contains no deployed program bytes").into());
    }
    Ok(())
}

fn decode_loader_state(data: &[u8], label: &str) -> Result<UpgradeableLoaderState, BoxError> {
    let mut input = data;
    <UpgradeableLoaderState as AccountDeserialize>::try_deserialize_unchecked(&mut input).map_err(
        |error| {
            invalid_data(format!(
                "failed to deserialize {label} UpgradeableLoaderState: {error}"
            ))
            .into()
        },
    )
}

fn validate_program_show(
    program_show: &Value,
    loader: &str,
    programdata: &str,
    deployment_slot: u64,
    upgrade_authority: Option<&str>,
    elf_length: usize,
    programdata_lamports: u64,
) -> Result<(), BoxError> {
    if required_string(program_show, "programId")? != METEORA_PROGRAM
        || required_string(program_show, "owner")? != loader
        || required_string(program_show, "programdataAddress")? != programdata
        || required_u64(program_show, "lastDeploySlot")? != deployment_slot
        || usize::try_from(required_u64(program_show, "dataLen")?)? != elf_length
        || required_u64(program_show, "lamports")? != programdata_lamports
    {
        return Err(invalid_data(
            "Agave program-show metadata does not match the response-derived deployment",
        )
        .into());
    }

    let shown_authority = program_show.get("authority").and_then(Value::as_str);
    if shown_authority != upgrade_authority {
        return Err(invalid_data(format!(
            "Agave program-show authority {shown_authority:?} does not match parsed authority \
             {upgrade_authority:?}"
        ))
        .into());
    }
    Ok(())
}

fn serialized_discriminant(data: &[u8]) -> Result<u32, BoxError> {
    let bytes: [u8; 4] = data
        .get(..4)
        .ok_or_else(|| invalid_data("loader state lacks a serialized discriminant"))?
        .try_into()?;
    Ok(u32::from_le_bytes(bytes))
}

fn first_differing_byte(left: &[u8], right: &[u8]) -> Option<usize> {
    left.iter()
        .zip(right)
        .position(|(left_byte, right_byte)| left_byte != right_byte)
        .map(|index| index + 1)
        .or_else(|| (left.len() != right.len()).then(|| left.len().min(right.len()) + 1))
}

fn required_field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, BoxError> {
    value
        .get(name)
        .ok_or_else(|| invalid_data(format!("missing JSON field {name}")).into())
}

fn required_string<'a>(value: &'a Value, name: &str) -> Result<&'a str, BoxError> {
    required_field(value, name)?
        .as_str()
        .ok_or_else(|| invalid_data(format!("JSON field {name} is not a string")).into())
}

fn required_u64(value: &Value, name: &str) -> Result<u64, BoxError> {
    required_field(value, name)?
        .as_u64()
        .ok_or_else(|| invalid_data(format!("JSON field {name} is not a u64")).into())
}

fn required_bool(value: &Value, name: &str) -> Result<bool, BoxError> {
    required_field(value, name)?
        .as_bool()
        .ok_or_else(|| invalid_data(format!("JSON field {name} is not a bool")).into())
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn display_path(path: &Path) -> String {
    path.display().to_string()
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
