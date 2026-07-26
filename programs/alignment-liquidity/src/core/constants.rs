use anchor_lang::{prelude::Pubkey, pubkey};

/// Canonical wrapped SOL mint used as token B for every supported pool.
pub const WSOL_MINT: Pubkey = pubkey!("So11111111111111111111111111111111111111112");

/// The only token program accepted for canonical wrapped SOL.
pub const LEGACY_TOKEN_PROGRAM: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

/// Canonical wrapped SOL uses nine raw-token decimal places.
pub const WSOL_DECIMALS: u8 = 9;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_wsol_constants_match_pinned_libraries() {
        assert_eq!(WSOL_MINT, anchor_spl::token::spl_token::native_mint::ID);
        assert_eq!(LEGACY_TOKEN_PROGRAM, anchor_spl::token::ID);
        assert_eq!(WSOL_DECIMALS, 9);
    }
}
