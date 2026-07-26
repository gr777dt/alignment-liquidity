use solana_pubkey::Pubkey;

pub const LOCAL_RPC_URL: &str = "http://127.0.0.1:18899";

pub const ALIGNMENT_LIQUIDITY_ID: Pubkey =
    solana_pubkey::pubkey!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");
pub const UPGRADEABLE_LOADER_ID: Pubkey =
    solana_pubkey::pubkey!("BPFLoaderUpgradeab1e11111111111111111111111");
pub const WRAPPER_PROGRAM_DATA: Pubkey =
    solana_pubkey::pubkey!("2CC1JVv9jJB6JetMWRqLLjLEpDuHdH5bc9D1K8SssGjs");
pub const WRAPPER_PROGRAM_DATA_BUMP: u8 = 255;
pub const CP_AMM_ID: Pubkey = solana_pubkey::pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
pub const CP_AMM_POOL_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC");
pub const CP_AMM_EVENT_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet");

pub const LEGACY_TOKEN_PROGRAM: Pubkey =
    solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const WSOL_MINT: Pubkey = solana_pubkey::pubkey!("So11111111111111111111111111111111111111112");
pub const WSOL_DECIMALS: u8 = 9;
pub const PROTOCOL_CONFIG: Pubkey =
    solana_pubkey::pubkey!("522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a");
pub const PROTOCOL_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN");
pub const PROTOCOL_AUTHORITY_WSOL_ATA: Pubkey =
    solana_pubkey::pubkey!("5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK");
pub const WSOL_BADGE_SENTINEL: Pubkey =
    solana_pubkey::pubkey!("8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP");
pub const PROTOCOL_CONFIG_BUMP: u8 = 248;
pub const PROTOCOL_AUTHORITY_BUMP: u8 = 255;
pub const WSOL_BADGE_SENTINEL_BUMP: u8 = 255;

pub const FIXTURE_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("DDcVPDdHQVGWdsDoTZWmTtgeT2sBKtDCfZyGHwvFBG2S");
pub const UNSUPPORTED_TOKEN_2022_MINT: Pubkey =
    solana_pubkey::pubkey!("Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c");
pub const UNSUPPORTED_TOKEN_2022_BADGE: Pubkey =
    solana_pubkey::pubkey!("DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf");

pub const TOKEN_BADGE_DISCRIMINATOR: [u8; 8] = [116, 219, 204, 229, 249, 116, 255, 150];
pub const TOKEN_BADGE_ACCOUNT_LEN: usize = 168;
pub const UNSUPPORTED_MINT_ACCOUNT_LEN: usize = 202;
