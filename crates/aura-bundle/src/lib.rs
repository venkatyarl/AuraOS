//! AuraOS Bundle Installer
//!
//! Handles installation, removal, and listing of `.aura` app bundles.
//!
//! Bundle format (`.aura` file):
//!   A directory archive (tar-like) containing:
//!     manifest.aura          — TOML bundle manifest
//!     bin/                   — compiled service/logic binaries
//!     ui/                    — UI assets (WASM/Lua/etc.)
//!     assets/                — images, fonts, etc.
//!     defs-schema/           — DEFS particle type definitions
//!
//! Installation locations:
//!   /opt/auraos/bundles/<bundle-id>/   — system bundles
//!   ~/.aura/bundles/<bundle-id>/        — user bundles

pub mod installer;
pub mod registry;
pub mod verify;

pub use installer::{BundleInstaller, InstallOptions, InstallResult};
pub use registry::{BundleRegistry, InstalledBundle};
pub use verify::BundleVerifier;

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ── Bundle location ───────────────────────────────────────────────────────────

/// Where to install a bundle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallTarget {
    /// System-wide: /opt/auraos/bundles/
    System,
    /// Current user only: ~/.aura/bundles/
    User,
    /// Hub-only install (no UI): /opt/auraos/hub-bundles/
    Hub,
}

impl InstallTarget {
    pub fn base_dir(&self) -> std::path::PathBuf {
        match self {
            Self::System => std::path::PathBuf::from("/opt/auraos/bundles"),
            Self::Hub => std::path::PathBuf::from("/opt/auraos/hub-bundles"),
            Self::User => {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
                std::path::PathBuf::from(home).join(".aura/bundles")
            }
        }
    }
}

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("bundle file not found: {0}")]
    FileNotFound(String),
    #[error("invalid bundle format: {0}")]
    InvalidFormat(String),
    #[error("manifest parse error: {0}")]
    ManifestError(String),
    #[error("verification failed: {0}")]
    VerificationFailed(String),
    #[error("bundle already installed: {0}")]
    AlreadyInstalled(String),
    #[error("bundle not installed: {0}")]
    NotInstalled(String),
    #[error("permission denied: need sudo for system install")]
    PermissionDenied,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
