use solana_pubkey::Pubkey;

pub const LOCAL_RPC_URL: &str = "http://127.0.0.1:18899";

pub const ALIGNMENT_LIQUIDITY_ID: Pubkey =
    solana_pubkey::pubkey!("EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv");
pub const CP_AMM_ID: Pubkey = solana_pubkey::pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
pub const CP_AMM_POOL_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC");
pub const CP_AMM_EVENT_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet");

pub const FIXTURE_AUTHORITY: Pubkey =
    solana_pubkey::pubkey!("DDcVPDdHQVGWdsDoTZWmTtgeT2sBKtDCfZyGHwvFBG2S");
pub const UNSUPPORTED_TOKEN_2022_MINT: Pubkey =
    solana_pubkey::pubkey!("Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c");
pub const UNSUPPORTED_TOKEN_2022_BADGE: Pubkey =
    solana_pubkey::pubkey!("DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf");

pub const TOKEN_BADGE_DISCRIMINATOR: [u8; 8] = [116, 219, 204, 229, 249, 116, 255, 150];
pub const TOKEN_BADGE_ACCOUNT_LEN: usize = 168;
pub const UNSUPPORTED_MINT_ACCOUNT_LEN: usize = 202;
