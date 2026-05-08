//! Pack a directory into a signed .aura bundle.

use crate::format::AuraHeader;
use crate::sign::{BundleSigner, hash_contents};
use crate::PackError;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct PackOptions {
    pub signing_key_path: Option<std::path::PathBuf>,
    pub compression_level: i32,
    pub include_source_hash: bool,
}

impl Default for PackOptions {
    fn default() -> Self {
        Self {
            signing_key_path: None,
            compression_level: 3,
            include_source_hash: true,
        }
    }
}

/// Pack a directory into a .aura bundle.
pub fn pack_directory(
    source_dir: &Path,
    output_path: &Path,
    opts: &PackOptions,
) -> Result<(), PackError> {
    // 1. Read manifest
    let manifest_path = source_dir.join("manifest.aura");
    if !manifest_path.exists() {
        return Err(PackError::InvalidFormat(
            "source directory missing manifest.aura".into(),
        ));
    }
    let manifest_data = std::fs::read(&manifest_path)?;

    // 2. Build compressed tar payload
    let payload_data = build_payload(source_dir, opts.compression_level)?;

    // 3. Build metadata
    let metadata = build_metadata(source_dir, opts)?;
    let metadata_json = serde_json::to_vec(&metadata)?;

    // 4. Sign manifest + payload
    let signer = match &opts.signing_key_path {
        Some(path) => Some(BundleSigner::load_or_generate(path)?),
        None => None,
    };

    let mut to_sign = Vec::new();
    to_sign.extend_from_slice(&manifest_data);
    to_sign.extend_from_slice(&payload_data);
    let signature = signer.as_ref().map(|s| s.sign(&to_sign)).unwrap_or_default();

    // 5. Compute offsets
    let header = AuraHeader::new(
        manifest_data.len() as u64,
        payload_data.len() as u64,
        signature.len() as u64,
        metadata_json.len() as u64,
    );

    // 6. Write file
    let mut file = std::fs::File::create(output_path)?;
    header.write(&mut file)?;
    file.write_all(&manifest_data)?;
    file.write_all(&payload_data)?;
    file.write_all(&signature)?;
    file.write_all(&metadata_json)?;

    log::info!(
        "Packed {} → {} (manifest={} payload={} sig={} meta={})",
        source_dir.display(),
        output_path.display(),
        manifest_data.len(),
        payload_data.len(),
        signature.len(),
        metadata_json.len()
    );

    Ok(())
}

fn build_payload(source_dir: &Path, level: i32) -> Result<Vec<u8>, PackError> {
    let mut encoder = zstd::stream::write::Encoder::new(Vec::new(), level)?;
    {
        let mut tar = tar::Builder::new(&mut encoder);
        for entry in walkdir::WalkDir::new(source_dir) {
            let entry = entry?;
            let path = entry.path();
            if path == source_dir {
                continue;
            }
            let rel = path.strip_prefix(source_dir).unwrap();
            if rel == std::path::Path::new("manifest.aura") {
                continue; // manifest is stored separately
            }
            if entry.file_type().is_file() {
                tar.append_path_with_name(path, rel)?;
            } else if entry.file_type().is_dir() {
                tar.append_dir(rel, path)?;
            }
        }
        tar.finish()?;
    }
    Ok(encoder.finish()?)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct PackMetadata {
    pack_date: String,
    pack_tool: String,
    source_hash: Option<String>,
}

fn build_metadata(source_dir: &Path, opts: &PackOptions) -> Result<PackMetadata, PackError> {
    let source_hash = if opts.include_source_hash {
        Some(hash_contents(source_dir)?)
    } else {
        None
    };
    Ok(PackMetadata {
        pack_date: chrono::Utc::now().to_rfc3339(),
        pack_tool: "aura-pack 0.1.0".into(),
        source_hash,
    })
}
