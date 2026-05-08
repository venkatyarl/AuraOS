//! Bundle installer — installs, upgrades, and removes .aura bundles

use crate::{
    BundleError, InstallTarget,
    registry::{BundleRegistry, InstalledBundle},
    verify::BundleVerifier,
};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Options for installation
#[derive(Debug, Clone)]
pub struct InstallOptions {
    pub target: InstallTarget,
    /// If true, replace an existing installation of the same bundle
    pub force: bool,
    /// If true, also install the hub-only variant to hub bundles dir
    pub install_hub_variant: bool,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            target: InstallTarget::System,
            force: false,
            install_hub_variant: true,
        }
    }
}

/// Result of a successful installation
#[derive(Debug)]
pub struct InstallResult {
    pub bundle_id: String,
    pub install_path: PathBuf,
    pub version: String,
    pub upgraded_from: Option<String>,
}

pub struct BundleInstaller {
    opts: InstallOptions,
}

impl BundleInstaller {
    pub fn new(opts: InstallOptions) -> Self {
        Self { opts }
    }

    /// Install a bundle from a directory
    /// (Phase 1: directory install; Phase 4: .aura archive format)
    pub fn install_dir(&self, bundle_dir: impl AsRef<Path>) -> Result<InstallResult, BundleError> {
        let bundle_dir = bundle_dir.as_ref();

        // 1. Verify structure
        BundleVerifier::verify_structure(bundle_dir)?;

        // 2. Parse manifest to get bundle ID and version
        let bundle_id = BundleVerifier::verify_manifest(bundle_dir)?;
        let version = self.read_version(bundle_dir).unwrap_or_else(|_| "0.1.0".into());
        let has_ui = bundle_dir.join("ui").exists();
        let has_hub = bundle_dir.join("bin").exists();

        // 3. Check for existing install
        let install_base = self.opts.target.base_dir();
        let install_path = install_base.join(&bundle_id);

        if install_path.exists() && !self.opts.force {
            return Err(BundleError::AlreadyInstalled(bundle_id));
        }

        // 4. Create install directory and copy files
        std::fs::create_dir_all(&install_path)?;
        copy_dir_recursive(bundle_dir, &install_path)?;

        // 5. If hub variant requested, also install to hub-bundles
        if self.opts.install_hub_variant && has_hub {
            let hub_base = InstallTarget::Hub.base_dir();
            let hub_path = hub_base.join(&bundle_id);
            std::fs::create_dir_all(&hub_path)?;
            // Hub variant: copy only bin/ and manifest.aura
            copy_subdir_if_exists(bundle_dir, &hub_path, "bin")?;
            let _ = std::fs::copy(
                bundle_dir.join("manifest.aura"),
                hub_path.join("manifest.aura"),
            );
        }

        // 6. Register in registry
        let mut registry = BundleRegistry::load(&install_base)?;
        let upgraded_from = registry.get(&bundle_id).map(|b| b.version.clone());

        let content_hash = BundleVerifier::hash_file(bundle_dir.join("manifest.aura"))
            .unwrap_or_else(|_| "unknown".into());

        registry.register(InstalledBundle {
            bundle_id: bundle_id.clone(),
            display_name: bundle_id.replace('.', " "), // Phase 4: read from manifest
            version: version.clone(),
            installed_at: now_secs(),
            install_target: format!("{:?}", self.opts.target).to_lowercase(),
            install_path: install_path.clone(),
            has_ui,
            has_hub,
            content_hash,
            capabilities: vec![],
            bus_publishes: vec![],
            bus_subscribes: vec![],
        })?;

        log::info!("Installed bundle {} v{} → {}", bundle_id, version, install_path.display());

        Ok(InstallResult {
            bundle_id,
            install_path,
            version,
            upgraded_from,
        })
    }

    /// Remove an installed bundle
    pub fn uninstall(&self, bundle_id: &str) -> Result<(), BundleError> {
        let install_base = self.opts.target.base_dir();
        let mut registry = BundleRegistry::load(&install_base)?;

        let bundle = registry.get(bundle_id)
            .ok_or_else(|| BundleError::NotInstalled(bundle_id.to_string()))?
            .clone();

        // Remove files
        if bundle.install_path.exists() {
            std::fs::remove_dir_all(&bundle.install_path)?;
        }

        // Remove hub variant
        let hub_path = InstallTarget::Hub.base_dir().join(bundle_id);
        if hub_path.exists() {
            std::fs::remove_dir_all(&hub_path)?;
        }

        registry.unregister(bundle_id)?;
        log::info!("Uninstalled bundle {}", bundle_id);
        Ok(())
    }

    fn read_version(&self, bundle_dir: &Path) -> Result<String, BundleError> {
        let manifest = std::fs::read_to_string(bundle_dir.join("manifest.aura"))?;
        let value: toml::Value = toml::from_str(&manifest)
            .map_err(|e| BundleError::ManifestError(e.to_string()))?;
        let version = value
            .get("app")
            .and_then(|a| a.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or("0.1.0")
            .to_string();
        Ok(version)
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), BundleError> {
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            std::fs::create_dir_all(&dst_path)?;
            copy_dir_recursive(&entry.path(), &dst_path)?;
        } else {
            std::fs::copy(entry.path(), &dst_path)?;
        }
    }
    Ok(())
}

fn copy_subdir_if_exists(src: &Path, dst: &Path, subdir: &str) -> Result<(), BundleError> {
    let src_sub = src.join(subdir);
    if src_sub.exists() {
        let dst_sub = dst.join(subdir);
        std::fs::create_dir_all(&dst_sub)?;
        copy_dir_recursive(&src_sub, &dst_sub)?;
    }
    Ok(())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
