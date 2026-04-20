//! nfe-core - Core types and error handling for NF-e

pub mod config;
pub mod error;
pub mod types;
pub mod utils;

pub use config::{Ambiente, Config};
pub use error::{Error, Result};
pub use types::*;
