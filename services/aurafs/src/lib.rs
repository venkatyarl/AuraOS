//! AuraFS — DEFS Filesystem Service
//!
//! Phase 1 (Ubuntu): FUSE userspace filesystem mounted at /aurafs
//! Phase 4 (AuraOS native): built into the kernel, FUSE layer removed
//!
//! DEFS (Data-Enriched File System) stores data as "particles" — semantic
//! units with relationships, content hashes, AI tags, and CoW snapshots.
//! Unlike traditional filesystems, every file understands what it is.

pub mod particle;
pub mod store;
pub mod index;

// FUSE filesystem only available on Linux
#[cfg(target_os = "linux")]
pub mod fuse_fs;

pub use particle::{Particle, ParticleKind, SemanticTag};
pub use store::ParticleStore;

#[cfg(target_os = "linux")]
pub use fuse_fs::DefsFs;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DefsError {
    #[error("Particle not found: {0}")]
    NotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("IO error: {0}")]
    Io(String),
    #[error("Corrupt data: {0}")]
    Corrupt(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
}
