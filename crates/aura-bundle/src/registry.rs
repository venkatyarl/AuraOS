//! Bundle registry — tracks installed bundles

use crate::BundleError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Metadata for an installed bundle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledBundle {
    pub bundle_id: String,
    pub display_name: String,
    pub version: String,
    pub installed_at: u64,
    pub install_target: String, // "system" | "user" | "hub"
    pub install_path: PathBuf,
    pub has_ui: bool,
    pub has_hub: bool,
    /// SHA-256 of the original .aura file
    pub content_hash: String,
    /// Capabilities granted to this bundle (from manifest + user approval)
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Bus topics this bundle publishes
    #[serde(default)]
    pub bus_publishes: Vec<String>,
    /// Bus topics this bundle subscribes to
    #[serde(default)]
    pub bus_subscribes: Vec<String>,
}

/// Registry of all installed bundles
pub struct BundleRegistry {
    registry_path: PathBuf,
    bundles: HashMap<String, InstalledBundle>,
}

impl BundleRegistry {
    const REGISTRY_FILE: &'static str = "registry.json";

    /// Load (or create) the registry at the given path
    pub fn load(base_dir: impl AsRef<Path>) -> Result<Self, BundleError> {
        let registry_path = base_dir.as_ref().join(Self::REGISTRY_FILE);
        std::fs::create_dir_all(base_dir.as_ref())?;

        let bundles = if registry_path.exists() {
            let data = std::fs::read(&registry_path)?;
            serde_json::from_slice(&data)?
        } else {
            HashMap::new()
        };

        Ok(Self { registry_path, bundles })
    }

    /// Default system registry
    pub fn system() -> Result<Self, BundleError> {
        Self::load("/opt/auraos/bundles")
    }

    /// Default user registry
    pub fn user() -> Result<Self, BundleError> {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
        Self::load(format!("{home}/.aura/bundles"))
    }

    /// Register a newly installed bundle
    pub fn register(&mut self, bundle: InstalledBundle) -> Result<(), BundleError> {
        self.bundles.insert(bundle.bundle_id.clone(), bundle);
        self.save()
    }

    /// Remove a bundle from the registry
    pub fn unregister(&mut self, bundle_id: &str) -> Result<(), BundleError> {
        if self.bundles.remove(bundle_id).is_none() {
            return Err(BundleError::NotInstalled(bundle_id.to_string()));
        }
        self.save()
    }

    /// Look up an installed bundle
    pub fn get(&self, bundle_id: &str) -> Option<&InstalledBundle> {
        self.bundles.get(bundle_id)
    }

    /// Check if a bundle is installed
    pub fn is_installed(&self, bundle_id: &str) -> bool {
        self.bundles.contains_key(bundle_id)
    }

    /// List all installed bundles
    pub fn list(&self) -> Vec<&InstalledBundle> {
        let mut list: Vec<&InstalledBundle> = self.bundles.values().collect();
        list.sort_by(|a, b| a.bundle_id.cmp(&b.bundle_id));
        list
    }

    /// List bundles that have a hub component
    pub fn hub_bundles(&self) -> Vec<&InstalledBundle> {
        self.bundles.values().filter(|b| b.has_hub).collect()
    }

    fn save(&self) -> Result<(), BundleError> {
        let json = serde_json::to_vec_pretty(&self.bundles)?;
        // Write atomically via temp file
        let tmp = self.registry_path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.registry_path)?;
        Ok(())
    }
}
