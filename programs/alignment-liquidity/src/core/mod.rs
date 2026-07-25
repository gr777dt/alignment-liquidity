pub mod errors;
pub mod seeds;

// Solana's SBF entrypoint macro expands to `core::panic!`. This crate's
// domain-level `core` module shadows the extern-prelude crate at that call
// site, so re-export the standard macro under the path the generated code
// expects.
pub use ::core::panic;
