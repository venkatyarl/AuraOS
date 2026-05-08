//! Asset catalog with automatic dark-mode and theme variant selection.
//!
//! Assets are organized as:
//!   assets/
//!     icons/
//!       app-icon.png
//!       app-icon@dark.png
//!       app-icon@light.png
//!     backgrounds/
//!       aurora.webp
//!       aurora@dark.webp
//!       aurora@light.webp
//!
//! At runtime, the catalog resolves the best variant based on the current theme.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Theme variant for an asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetVariant {
    Default,
    Light,
    Dark,
    HighContrast,
}

/// An asset catalog for a bundle.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssetCatalog {
    /// Map of logical asset name → list of available variants.
    pub assets: HashMap<String, Vec<AssetEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetEntry {
    pub variant: AssetVariant,
    pub path: String,
    pub content_type: String,
}

impl AssetCatalog {
    /// Scan a directory tree and build a catalog.
    pub fn scan(asset_dir: &Path) -> Self {
        let mut catalog = Self::default();
        for entry in walkdir::WalkDir::new(asset_dir) {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy();
            let rel = entry.path().strip_prefix(asset_dir).unwrap().to_string_lossy().to_string();

            let (base_name, variant) = Self::parse_variant(&file_name);
            let content_type = match entry.path().extension().and_then(|s| s.to_str()) {
                Some("png") => "image/png",
                Some("jpg") | Some("jpeg") => "image/jpeg",
                Some("webp") => "image/webp",
                Some("svg") => "image/svg+xml",
                Some("ttf") => "font/ttf",
                Some("woff2") => "font/woff2",
                Some("wav") => "audio/wav",
                Some("mp3") => "audio/mpeg",
                _ => "application/octet-stream",
            }
            .to_string();

            catalog
                .assets
                .entry(base_name.to_string())
                .or_default()
                .push(AssetEntry {
                    variant,
                    path: rel,
                    content_type,
                });
        }
        catalog
    }

    /// Resolve the best variant for a given asset and theme.
    pub fn resolve(&self, name: &str, theme: AssetVariant) -> Option<&AssetEntry> {
        let entries = self.assets.get(name)?;
        // Exact match
        if let Some(e) = entries.iter().find(|e| e.variant == theme) {
            return Some(e);
        }
        // Fall back to default
        entries.iter().find(|e| e.variant == AssetVariant::Default)
    }

    fn parse_variant(file_name: &str) -> (String, AssetVariant) {
        let stem = Path::new(file_name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        if stem.ends_with("@dark") {
            (stem[..stem.len() - 5].to_string(), AssetVariant::Dark)
        } else if stem.ends_with("@light") {
            (stem[..stem.len() - 6].to_string(), AssetVariant::Light)
        } else if stem.ends_with("@hc") {
            (stem[..stem.len() - 3].to_string(), AssetVariant::HighContrast)
        } else {
            (stem.to_string(), AssetVariant::Default)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_variant() {
        assert_eq!(
            AssetCatalog::parse_variant("icon@dark.png"),
            ("icon".to_string(), AssetVariant::Dark)
        );
        assert_eq!(
            AssetCatalog::parse_variant("icon@light.png"),
            ("icon".to_string(), AssetVariant::Light)
        );
        assert_eq!(
            AssetCatalog::parse_variant("icon.png"),
            ("icon".to_string(), AssetVariant::Default)
        );
    }
}
