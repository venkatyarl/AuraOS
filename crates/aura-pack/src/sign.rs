//! Ed25519 signing and verification for .aura bundles.

use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SigningError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid key: {0}")]
    InvalidKey(String),
    #[error("Signature verification failed")]
    VerificationFailed,
    #[error("Hex decode error")]
    HexDecode,
}

/// Sign and verify .aura bundles.
pub struct BundleSigner {
    keypair: SigningKey,
}

impl BundleSigner {
    /// Load existing key or generate a new one.
    pub fn load_or_generate(path: &Path) -> Result<Self, SigningError> {
        if path.exists() {
            let hex_key = std::fs::read_to_string(path)?;
            let bytes = hex::decode(hex_key.trim()).map_err(|_| SigningError::HexDecode)?;
            let seed: [u8; 32] = bytes
                .try_into()
                .map_err(|_| SigningError::InvalidKey("wrong seed length".into()))?;
            let keypair = SigningKey::from_bytes(&seed);
            Ok(Self { keypair })
        } else {
            let mut seed = [0u8; 32];
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut seed);
            let keypair = SigningKey::from_bytes(&seed);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let hex_key = hex::encode(keypair.to_bytes());
            std::fs::write(path, hex_key)?;
            Ok(Self { keypair })
        }
    }

    /// Sign arbitrary data.
    pub fn sign(&self, data: &[u8]) -> Vec<u8> {
        let signature = self.keypair.sign(data);
        let mut out = Vec::with_capacity(64 + 32);
        out.extend_from_slice(&signature.to_bytes());
        out.extend_from_slice(self.keypair.verifying_key().as_bytes());
        out
    }

    /// Return the public key as hex.
    pub fn public_key_hex(&self) -> String {
        hex::encode(self.keypair.verifying_key().as_bytes())
    }
}

/// Verify bundle signatures without access to the private key.
pub struct BundleVerifier;

impl BundleVerifier {
    /// Verify signature against data.
    /// `sig` must be 64 bytes signature + 32 bytes public key.
    pub fn verify(data: &[u8], sig: &[u8]) -> Result<(), SigningError> {
        if sig.len() != 96 {
            return Err(SigningError::InvalidKey(format!(
                "signature length {} != 96",
                sig.len()
            )));
        }
        let sig_bytes: [u8; 64] = sig[..64]
            .try_into()
            .map_err(|_| SigningError::InvalidKey("bad sig length".into()))?;
        let pk_bytes: [u8; 32] = sig[64..96]
            .try_into()
            .map_err(|_| SigningError::InvalidKey("bad pk length".into()))?;
        let pk = VerifyingKey::from_bytes(&pk_bytes)
            .map_err(|e| SigningError::InvalidKey(format!("{e}")))?;
        let signature = ed25519_dalek::Signature::from_bytes(&sig_bytes);
        pk.verify(data, &signature)
            .map_err(|_| SigningError::VerificationFailed)
    }

    /// Verify by reading the bundle file directly.
    pub fn verify_bundle(bundle_path: &Path) -> Result<String, SigningError> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = std::fs::File::open(bundle_path)?;
        let header = crate::format::AuraHeader::read(&file)?;

        // Read manifest + payload
        let mut data = Vec::new();
        file.seek(SeekFrom::Start(crate::format::AURA_HEADER_SIZE as u64))?;
        let manifest_payload_len = (header.signature_offset - header.manifest_offset) as usize;
        let mut buf = vec![0u8; manifest_payload_len];
        file.read_exact(&mut buf)?;
        data.extend_from_slice(&buf);

        // Read signature
        file.seek(SeekFrom::Start(header.signature_offset))?;
        let mut sig = vec![0u8; header.signature_size as usize];
        file.read_exact(&mut sig)?;

        Self::verify(&data, &sig)?;
        let pk_hex = hex::encode(&sig[64..96]);
        Ok(pk_hex)
    }
}

/// Hash the contents of a file or directory for integrity checks.
pub fn hash_contents(path: &Path) -> Result<String, SigningError> {
    let mut hasher = Sha256::new();
    if path.is_file() {
        let data = std::fs::read(path)?;
        hasher.update(&data);
    } else if path.is_dir() {
        let mut entries: Vec<_> = walkdir::WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .collect();
        entries.sort_by(|a, b| a.path().cmp(b.path()));
        for entry in entries {
            hasher.update(entry.path().to_string_lossy().as_bytes());
            if entry.file_type().is_file() {
                let data = std::fs::read(entry.path())?;
                hasher.update(&data);
            }
        }
    }
    Ok(hex::encode(hasher.finalize()))
}
