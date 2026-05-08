//! AuraOS App Bundle Packaging Library
//!
//! Core types and functions for the `.aura` archive format:
//! - Pack: directory → signed `.aura` archive
//! - Unpack: `.aura` → directory with signature verification
//! - Delta: generate and apply binary patches between versions
//! - AssetCatalog: dark-mode-aware asset bundling
//! - Receipt: track installed files for clean uninstall

pub mod asset_catalog;
pub mod delta;
pub mod format;
pub mod pack;
pub mod receipt;
pub mod sign;
pub mod unpack;

pub use asset_catalog::{AssetCatalog, AssetVariant};
pub use delta::{DeltaPatch, DeltaPatcher};
pub use format::{AuraHeader, AURA_HEADER_SIZE, AURA_MAGIC};
pub use pack::{PackOptions, pack_directory};
pub use receipt::{InstallReceipt, ReceiptEntry};
pub use sign::{BundleSigner, BundleVerifier, SigningError};
pub use unpack::{UnpackOptions, unpack_bundle};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("TOML error: {0}")]
    Toml(#[from] toml::ser::Error),
    #[error("Signing error: {0}")]
    Signing(#[from] sign::SigningError),
    #[error("Verification failed: {0}")]
    VerificationFailed(String),
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    #[error("Delta error: {0}")]
    Delta(String),
    #[error("Walkdir error: {0}")]
    Walkdir(#[from] walkdir::Error),
}
