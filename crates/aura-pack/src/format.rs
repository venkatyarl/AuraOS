//! .aura file format header
//!
//! Layout:
//!   [0..4]      magic: "AURA"
//!   [4..8]      version: u32 LE (currently 1)
//!   [8..16]     manifest offset: u64 LE
//!   [16..24]    manifest size: u64 LE
//!   [24..32]    payload offset: u64 LE
//!   [32..40]    payload size: u64 LE
//!   [40..48]    signature offset: u64 LE
//!   [48..56]    signature size: u64 LE
//!   [56..64]    metadata offset: u64 LE
//!   [64..72]    metadata size: u64 LE
//!   [72..256]   reserved (zero-padded)
//!
//! After header:
//!   manifest    — raw TOML (manifest.aura)
//!   payload     — zstd-compressed tar
//!   signature   — Ed25519 signature (64 bytes) + public key (32 bytes)
//!   metadata    — JSON { pack_date, pack_tool, source_hash }

use std::io::{Read, Write};

pub const AURA_MAGIC: &[u8] = b"AURA";
pub const AURA_VERSION: u32 = 1;
pub const AURA_HEADER_SIZE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuraHeader {
    pub version: u32,
    pub manifest_offset: u64,
    pub manifest_size: u64,
    pub payload_offset: u64,
    pub payload_size: u64,
    pub signature_offset: u64,
    pub signature_size: u64,
    pub metadata_offset: u64,
    pub metadata_size: u64,
}

impl AuraHeader {
    pub fn new(manifest_len: u64, payload_len: u64, signature_len: u64, metadata_len: u64) -> Self {
        let manifest_offset = AURA_HEADER_SIZE as u64;
        let payload_offset = manifest_offset + manifest_len;
        let signature_offset = payload_offset + payload_len;
        let metadata_offset = signature_offset + signature_len;
        Self {
            version: AURA_VERSION,
            manifest_offset,
            manifest_size: manifest_len,
            payload_offset,
            payload_size: payload_len,
            signature_offset,
            signature_size: signature_len,
            metadata_offset,
            metadata_size: metadata_len,
        }
    }

    pub fn write<W: Write>(&self, mut w: W) -> std::io::Result<()> {
        w.write_all(AURA_MAGIC)?;
        w.write_all(&self.version.to_le_bytes())?;
        w.write_all(&self.manifest_offset.to_le_bytes())?;
        w.write_all(&self.manifest_size.to_le_bytes())?;
        w.write_all(&self.payload_offset.to_le_bytes())?;
        w.write_all(&self.payload_size.to_le_bytes())?;
        w.write_all(&self.signature_offset.to_le_bytes())?;
        w.write_all(&self.signature_size.to_le_bytes())?;
        w.write_all(&self.metadata_offset.to_le_bytes())?;
        w.write_all(&self.metadata_size.to_le_bytes())?;
        // Pad to 256 bytes
        let written = 4 + 4 + 8 * 8;
        let padding = AURA_HEADER_SIZE - written;
        w.write_all(&vec![0u8; padding])?;
        Ok(())
    }

    pub fn read<R: Read>(mut r: R) -> std::io::Result<Self> {
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if &magic != AURA_MAGIC {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "not an .aura bundle (bad magic)",
            ));
        }
        let mut buf8 = [0u8; 8];
        let mut buf4 = [0u8; 4];

        r.read_exact(&mut buf4)?;
        let version = u32::from_le_bytes(buf4);

        r.read_exact(&mut buf8)?;
        let manifest_offset = u64::from_le_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let manifest_size = u64::from_le_bytes(buf8);

        r.read_exact(&mut buf8)?;
        let payload_offset = u64::from_le_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let payload_size = u64::from_le_bytes(buf8);

        r.read_exact(&mut buf8)?;
        let signature_offset = u64::from_le_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let signature_size = u64::from_le_bytes(buf8);

        r.read_exact(&mut buf8)?;
        let metadata_offset = u64::from_le_bytes(buf8);
        r.read_exact(&mut buf8)?;
        let metadata_size = u64::from_le_bytes(buf8);

        // Skip reserved padding
        let read = 4 + 4 + 8 * 8;
        let padding = AURA_HEADER_SIZE - read;
        let mut discard = vec![0u8; padding];
        r.read_exact(&mut discard)?;

        Ok(Self {
            version,
            manifest_offset,
            manifest_size,
            payload_offset,
            payload_size,
            signature_offset,
            signature_size,
            metadata_offset,
            metadata_size,
        })
    }
}
