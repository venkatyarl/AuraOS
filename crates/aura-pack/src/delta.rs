//! Delta patch generation and application for .aura bundles.
//!
//! Uses a simple byte-level diff: compute old/new hashes, then for each file
//! that changed, store a compressed replacement. For unchanged files, store
//! a reference (copy-from-old) instruction.
//!
//! This is NOT a bsdiff implementation (which requires C deps). Instead it's a
//! file-level delta that is fast, pure-Rust, and works well for AuraOS bundles
//! where most changes are isolated to a few files.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeltaError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Compression error: {0}")]
    Compression(String),
    #[error("Patch application failed: {0}")]
    ApplyFailed(String),
    #[error("Walkdir error: {0}")]
    Walkdir(#[from] walkdir::Error),
}

/// A single delta patch file.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeltaPatch {
    pub from_version: String,
    pub to_version: String,
    pub from_hash: String,
    pub to_hash: String,
    pub instructions: Vec<DeltaInstruction>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum DeltaInstruction {
    /// Copy this file unchanged from the old bundle.
    Copy { path: String, old_hash: String },
    /// Replace this file with new compressed content.
    Replace { path: String, new_hash: String, compressed_data: Vec<u8> },
    /// Delete this file (removed in new version).
    Delete { path: String },
    /// New file (didn't exist in old version).
    Add { path: String, new_hash: String, compressed_data: Vec<u8> },
}

/// Generate and apply delta patches.
pub struct DeltaPatcher;

impl DeltaPatcher {
    /// Generate a delta patch from old_dir to new_dir.
    pub fn generate(
        old_dir: &Path,
        new_dir: &Path,
        from_version: &str,
        to_version: &str,
    ) -> Result<DeltaPatch, DeltaError> {
        let old_files = Self::hash_tree(old_dir)?;
        let new_files = Self::hash_tree(new_dir)?;

        let mut instructions = Vec::new();

        // Detect additions and changes
        for (path, new_hash) in &new_files {
            match old_files.get(path) {
                Some(old_hash) if old_hash == new_hash => {
                    instructions.push(DeltaInstruction::Copy {
                        path: path.clone(),
                        old_hash: old_hash.clone(),
                    });
                }
                _ => {
                    let full_path = new_dir.join(path);
                    let data = std::fs::read(&full_path)?;
                    let compressed = Self::compress(&data)?;
                    instructions.push(DeltaInstruction::Replace {
                        path: path.clone(),
                        new_hash: new_hash.clone(),
                        compressed_data: compressed,
                    });
                }
            }
        }

        // Detect deletions
        for (path, _) in &old_files {
            if !new_files.contains_key(path) {
                instructions.push(DeltaInstruction::Delete {
                    path: path.clone(),
                });
            }
        }

        // Sort for deterministic output
        instructions.sort_by(|a, b| Self::path_of(a).cmp(Self::path_of(b)));

        Ok(DeltaPatch {
            from_version: from_version.to_string(),
            to_version: to_version.to_string(),
            from_hash: Self::hash_dir(old_dir)?,
            to_hash: Self::hash_dir(new_dir)?,
            instructions,
        })
    }

    /// Apply a delta patch to old_dir, producing output_dir.
    pub fn apply(
        old_dir: &Path,
        patch: &DeltaPatch,
        output_dir: &Path,
    ) -> Result<(), DeltaError> {
        // Validate old directory hash
        let old_hash = Self::hash_dir(old_dir)?;
        if old_hash != patch.from_hash {
            return Err(DeltaError::ApplyFailed(format!(
                "old dir hash mismatch: expected {}, got {}",
                patch.from_hash, old_hash
            )));
        }

        std::fs::create_dir_all(output_dir)?;

        // Track which files from old we need to copy
        let mut copies_needed: HashMap<String, String> = HashMap::new();
        for inst in &patch.instructions {
            if let DeltaInstruction::Copy { path, old_hash } = inst {
                copies_needed.insert(path.clone(), old_hash.clone());
            }
        }

        // Copy all files from old, then apply modifications
        for (rel_path, hash) in Self::hash_tree(old_dir)? {
            if let Some(expected_hash) = copies_needed.get(&rel_path) {
                if &hash != expected_hash {
                    return Err(DeltaError::ApplyFailed(format!(
                        "old file {} hash mismatch",
                        rel_path
                    )));
                }
                let src = old_dir.join(&rel_path);
                let dst = output_dir.join(&rel_path);
                if let Some(parent) = dst.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&src, &dst)?;
            }
        }

        // Apply replacements, additions, and deletions
        for inst in &patch.instructions {
            match inst {
                DeltaInstruction::Replace { path, compressed_data, .. } => {
                    let data = Self::decompress(compressed_data)?;
                    let dst = output_dir.join(path);
                    if let Some(parent) = dst.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&dst, &data)?;
                }
                DeltaInstruction::Add { path, compressed_data, .. } => {
                    let data = Self::decompress(compressed_data)?;
                    let dst = output_dir.join(path);
                    if let Some(parent) = dst.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&dst, &data)?;
                }
                DeltaInstruction::Delete { path } => {
                    let _ = std::fs::remove_file(output_dir.join(path));
                }
                DeltaInstruction::Copy { .. } => {} // already handled
            }
        }

        // Verify output hash
        let out_hash = Self::hash_dir(output_dir)?;
        if out_hash != patch.to_hash {
            return Err(DeltaError::ApplyFailed(format!(
                "output dir hash mismatch: expected {}, got {}",
                patch.to_hash, out_hash
            )));
        }

        Ok(())
    }

    fn hash_tree(dir: &Path) -> Result<HashMap<String, String>, DeltaError> {
        let mut map = HashMap::new();
        for entry in walkdir::WalkDir::new(dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                let rel = entry.path().strip_prefix(dir).unwrap().to_string_lossy().to_string();
                let data = std::fs::read(entry.path())?;
                let hash = hex::encode(Sha256::digest(&data));
                map.insert(rel, hash);
            }
        }
        Ok(map)
    }

    fn hash_dir(dir: &Path) -> Result<String, DeltaError> {
        let mut hasher = Sha256::new();
        let mut entries: Vec<_> = Self::hash_tree(dir)?.into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (path, hash) in entries {
            hasher.update(path.as_bytes());
            hasher.update(hash.as_bytes());
        }
        Ok(hex::encode(hasher.finalize()))
    }

    fn compress(data: &[u8]) -> Result<Vec<u8>, DeltaError> {
        let mut encoder = zstd::stream::write::Encoder::new(Vec::new(), 3)
            .map_err(|e| DeltaError::Compression(e.to_string()))?;
        encoder.write_all(data)?;
        encoder.finish().map_err(|e| DeltaError::Compression(e.to_string()))
    }

    fn decompress(data: &[u8]) -> Result<Vec<u8>, DeltaError> {
        let mut decoder = zstd::stream::read::Decoder::new(data)?;
        let mut out = Vec::new();
        decoder.read_to_end(&mut out)?;
        Ok(out)
    }

    fn path_of(inst: &DeltaInstruction) -> &str {
        match inst {
            DeltaInstruction::Copy { path, .. } => path,
            DeltaInstruction::Replace { path, .. } => path,
            DeltaInstruction::Delete { path } => path,
            DeltaInstruction::Add { path, .. } => path,
        }
    }
}

use std::io::Read;
