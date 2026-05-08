//! Unpack a .aura bundle with optional signature verification.


use crate::sign::BundleVerifier;
use crate::PackError;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct UnpackOptions {
    pub verify_signature: bool,
    pub require_signature: bool,
}

impl Default for UnpackOptions {
    fn default() -> Self {
        Self {
            verify_signature: true,
            require_signature: true,
        }
    }
}

/// Unpack a .aura bundle to a directory.
pub fn unpack_bundle(
    bundle_path: &Path,
    output_dir: &Path,
    opts: &UnpackOptions,
) -> Result<UnpackResult, PackError> {
    let mut file = std::fs::File::open(bundle_path)?;
    let header = crate::format::AuraHeader::read(&file)?;

    // Verify signature first
    let sig_valid = if header.signature_size > 0 {
        file.seek(SeekFrom::Start(header.signature_offset))?;
        let mut sig = vec![0u8; header.signature_size as usize];
        file.read_exact(&mut sig)?;

        let mut data = Vec::new();
        file.seek(SeekFrom::Start(header.manifest_offset))?;
        let total_len = (header.signature_offset - header.manifest_offset) as usize;
        let mut buf = vec![0u8; total_len];
        file.read_exact(&mut buf)?;
        data.extend_from_slice(&buf);

        let valid = BundleVerifier::verify(&data, &sig).is_ok();
        if !valid && opts.require_signature {
            return Err(PackError::VerificationFailed(
                "bundle signature invalid".into(),
            ));
        }
        Some(valid)
    } else {
        if opts.require_signature {
            return Err(PackError::VerificationFailed(
                "bundle has no signature".into(),
            ));
        }
        None
    };

    // Read manifest
    file.seek(SeekFrom::Start(header.manifest_offset))?;
    let mut manifest = vec![0u8; header.manifest_size as usize];
    file.read_exact(&mut manifest)?;

    // Read and decompress payload
    file.seek(SeekFrom::Start(header.payload_offset))?;
    let mut payload = vec![0u8; header.payload_size as usize];
    file.read_exact(&mut payload)?;

    let mut decoder = zstd::stream::read::Decoder::new(&payload[..])?;
    let mut archive = tar::Archive::new(&mut decoder);
    archive.unpack(output_dir)?;

    // Write manifest separately (it's not in the tar)
    std::fs::write(output_dir.join("manifest.aura"), &manifest)?;

    // Read metadata
    let metadata = if header.metadata_size > 0 {
        file.seek(SeekFrom::Start(header.metadata_offset))?;
        let mut meta = vec![0u8; header.metadata_size as usize];
        file.read_exact(&mut meta)?;
        serde_json::from_slice(&meta).ok()
    } else {
        None
    };

    log::info!(
        "Unpacked {} → {} (sig_valid={:?})",
        bundle_path.display(),
        output_dir.display(),
        sig_valid
    );

    Ok(UnpackResult {
        manifest: String::from_utf8_lossy(&manifest).to_string(),
        sig_valid,
        metadata,
    })
}

#[derive(Debug)]
pub struct UnpackResult {
    pub manifest: String,
    pub sig_valid: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}
