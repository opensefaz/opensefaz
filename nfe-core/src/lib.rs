//! nfe-core - Core types and error handling for NF-e

pub mod error;
pub mod config;
pub mod types;
pub mod utils;

pub use error::{Error, Result};
pub use config::{Config, Ambiente};
pub use types::*;