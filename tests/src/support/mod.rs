//! Small, synchronous helpers shared by the fixed local-validator test suite.

pub mod assertions;
pub mod constants;
pub mod fixtures;
pub mod instruction;
pub mod pda;
pub mod rpc;
pub mod token;
pub mod transaction;

pub type SupportError = Box<dyn std::error::Error + Send + Sync>;
pub type SupportResult<T> = Result<T, SupportError>;
