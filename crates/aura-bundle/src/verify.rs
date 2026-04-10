//! Bundle verification — integrity and signature checking

use crate::BundleError;
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct BundleVerifier;

impl BundleVerifier {
    /// Compute SHA-256 of a bundle file
    pub fn hash_file(path: impl AsRef<Path>) -> Result<String, BundleError> {
        let data = std::fs::read(path.as_ref())?;
        let hash = Sha256::digest(&data);
        Ok(format!("{hash:x}"))
    }

    /// Verify a bundle directory has required structure
    pub fn verify_structure(bundle_dir: impl AsRef<Path>) -> Result<(), BundleError> {
        let dir = bundle_dir.as_ref();

        if !dir.exists() {
            return Err(BundleError::InvalidFormat(
                "bundle directory does not exist".into(),
            ));
        }

        // manifest.aura must be present
        let manifest_path = dir.join("manifest.aura");
        if !manifest_path.exists() {
            return Err(BundleError::InvalidFormat(
                "missing manifest.aura".into(),
            ));
        }

        // At least one of bin/ or ui/ must be present
        let has_bin = dir.join("bin").exists();
        let has_ui = dir.join("ui").exists();
        if !has_bin && !has_ui {
            return Err(BundleError::InvalidFormat(
                "bundle must have bin/ or ui/ directory".into(),
            ));
        }

        Ok(())
    }

    /// Verify the manifest parses correctly
    pub fn verify_manifest(bundle_dir: impl AsRef<Path>) -> Result<String, BundleError> {
        let manifest_path = bundle_dir.as_ref().join("manifest.aura");
        let content = std::fs::read_to_string(&manifest_path)?;

        // Phase 1: just check it's valid TOML with a bundle_id field
        // Phase 4: full AuraManifest parse + validation
        let value: toml::Value = toml::from_str(&content).map_err(|e| {
            BundleError::ManifestError(format!("TOML parse error: {e}"))
        })?;

        let bundle_id = value
            .get("app")
            .and_then(|a| a.get("bundle_id"))
            .and_then(|id| id.as_str())
            .ok_or_else(|| BundleError::ManifestError("missing app.bundle_id".into()))?;

        Ok(bundle_id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn missing_dir_fails() {
        let result = BundleVerifier::verify_structure("/tmp/nonexistent-aura-bundle-xyz");
        assert!(matches!(result, Err(BundleError::InvalidFormat(_))));
    }
}
