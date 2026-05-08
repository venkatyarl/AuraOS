//! Install receipt system for clean uninstall.
//!
//! Every installed bundle writes a receipt file that records:
//! - All files installed
//! - Symlinks created
//! - Capabilities granted
//! - Bus topics registered
//!
//! On uninstall, the receipt is read and all tracked artifacts are removed.

use serde::{Deserialize, Serialize};

use std::path::{Path, PathBuf};

/// Receipt written at install time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallReceipt {
    pub bundle_id: String,
    pub version: String,
    pub installed_at: u64,
    pub install_target: String,
    pub entries: Vec<ReceiptEntry>,
    pub capabilities_granted: Vec<String>,
    pub bus_topics: Vec<String>,
    pub signing_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReceiptEntry {
    File { path: PathBuf, hash: String },
    Symlink { path: PathBuf, target: PathBuf },
    Dir { path: PathBuf },
}

impl InstallReceipt {
    pub fn new(bundle_id: &str, version: &str, target: &str) -> Self {
        Self {
            bundle_id: bundle_id.to_string(),
            version: version.to_string(),
            installed_at: now(),
            install_target: target.to_string(),
            entries: Vec::new(),
            capabilities_granted: Vec::new(),
            bus_topics: Vec::new(),
            signing_key: None,
        }
    }

    /// Add a file entry with SHA-256 hash.
    pub fn add_file(&mut self, path: &Path, hash: &str) {
        self.entries.push(ReceiptEntry::File {
            path: path.to_path_buf(),
            hash: hash.to_string(),
        });
    }

    /// Add a directory entry.
    pub fn add_dir(&mut self, path: &Path) {
        self.entries.push(ReceiptEntry::Dir {
            path: path.to_path_buf(),
        });
    }

    /// Add a symlink entry.
    pub fn add_symlink(&mut self, path: &Path, target: &Path) {
        self.entries.push(ReceiptEntry::Symlink {
            path: path.to_path_buf(),
            target: target.to_path_buf(),
        });
    }

    /// Uninstall everything tracked by this receipt.
    pub fn uninstall(&self) -> std::io::Result<()> {
        // Remove in reverse order so files are deleted before their parent dirs
        let mut to_remove: Vec<_> = self.entries.iter().collect();
        to_remove.reverse();

        for entry in to_remove {
            match entry {
                ReceiptEntry::File { path, .. } => {
                    if path.exists() {
                        std::fs::remove_file(path)?;
                    }
                }
                ReceiptEntry::Symlink { path, .. } => {
                    if path.exists() || path.is_symlink() {
                        std::fs::remove_file(path)?;
                    }
                }
                ReceiptEntry::Dir { path } => {
                    if path.exists() {
                        // Only remove if empty
                        if let Ok(mut iter) = std::fs::read_dir(path) {
                            if iter.next().is_none() {
                                std::fs::remove_dir(path)?;
                            }
                        }
                    }
                }
            }
        }

        // Remove receipt file itself
        let receipt_path = self.receipt_path();
        if receipt_path.exists() {
            std::fs::remove_file(&receipt_path)?;
        }

        Ok(())
    }

    /// Save receipt to disk.
    pub fn save(&self) -> std::io::Result<()> {
        let path = self.receipt_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self).unwrap();
        std::fs::write(&path, json)?;
        Ok(())
    }

    /// Load receipt from disk.
    pub fn load(bundle_id: &str) -> std::io::Result<Self> {
        let path = Self::receipt_path_for(bundle_id);
        let json = std::fs::read_to_string(&path)?;
        let receipt = serde_json::from_str(&json)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(receipt)
    }

    fn receipt_path(&self) -> PathBuf {
        Self::receipt_path_for(&self.bundle_id)
    }

    fn receipt_path_for(bundle_id: &str) -> PathBuf {
        let base = std::env::var("AURA_RECEIPT_DIR")
            .unwrap_or_else(|_| "/opt/auraos/receipts".to_string());
        PathBuf::from(base).join(format!("{}.json", bundle_id))
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
