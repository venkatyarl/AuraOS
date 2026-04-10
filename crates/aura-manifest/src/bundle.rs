use serde::{Deserialize, Serialize};

/// Whether this is a full bundle (human-centric) or hub-only bundle (agent-centric)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BundleFlavor {
    /// Full bundle: UI + Intent + Service + Logic + Data
    /// Installed on human-centric AuraOS computers
    #[default]
    Full,
    /// Hub bundle: Service + Logic + Data only (no UI)
    /// Installed on agent-centric AuraOS computers
    Hub,
}

/// The structure of a compiled .aura bundle on disk
///
/// ```text
/// com.southwest.flights.aura/
///   manifest.aura          <- this manifest
///   bin/                   <- compiled executables
///   ui/                    <- UI layer assets (Full only)
///     surfaces/            <- AuraOS surface definitions
///     assets/              <- images, fonts, icons
///   service/               <- Service Layer shared library
///     libservice.so
///   logic/                 <- Logic Layer
///     liblogic.so
///   data/                  <- Data Layer schemas + migrations
///     schema.defs
///   sig/                   <- Cryptographic signature
///     manifest.sig
///     bundle.sig
/// ```
pub struct BundleLayout {
    pub root: std::path::PathBuf,
}

impl BundleLayout {
    pub fn new(root: impl Into<std::path::PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn manifest_path(&self) -> std::path::PathBuf {
        self.root.join("manifest.aura")
    }

    pub fn ui_dir(&self) -> std::path::PathBuf {
        self.root.join("ui")
    }

    pub fn service_dir(&self) -> std::path::PathBuf {
        self.root.join("service")
    }

    pub fn logic_dir(&self) -> std::path::PathBuf {
        self.root.join("logic")
    }

    pub fn data_dir(&self) -> std::path::PathBuf {
        self.root.join("data")
    }

    pub fn sig_dir(&self) -> std::path::PathBuf {
        self.root.join("sig")
    }
}
