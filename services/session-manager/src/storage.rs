//! Session persistence — save/load hibernated sessions

use crate::{FrozenSurface, UserSession};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Serializable snapshot of a session for disk storage
#[derive(Serialize, Deserialize, Debug)]
pub struct SessionSnapshot {
    pub user_id: String,
    pub display_name: String,
    pub started_at: u64,
    pub last_active_at: u64,
    pub surfaces: Vec<FrozenSurface>,
    pub companion_context: Vec<u8>,
}

impl SessionSnapshot {
    pub fn from_session(session: &UserSession) -> Self {
        Self {
            user_id: session.user_id.clone(),
            display_name: session.display_name.clone(),
            started_at: session.started_at,
            last_active_at: session.last_active_at,
            surfaces: session.surfaces.clone(),
            companion_context: session.companion_context.clone(),
        }
    }
}

/// Manages on-disk session persistence
pub struct SessionStorage {
    base_dir: PathBuf,
}

impl SessionStorage {
    pub fn new(base_dir: impl Into<PathBuf>) -> std::io::Result<Self> {
        let base_dir = base_dir.into();
        std::fs::create_dir_all(&base_dir)?;
        Ok(Self { base_dir })
    }

    /// Create storage without verifying the directory exists.
    /// Used as a last-resort fallback when all directories fail.
    pub fn new_unchecked(base_dir: impl Into<PathBuf>) -> Self {
        Self { base_dir: base_dir.into() }
    }

    /// Save a session snapshot to disk (hibernation)
    pub fn hibernate(&self, session: &UserSession) -> std::io::Result<()> {
        let snapshot = SessionSnapshot::from_session(session);
        let path = self.snapshot_path(&session.user_id);
        let json = serde_json::to_vec_pretty(&snapshot)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&path, json)?;
        log::info!("Hibernated session for {} → {}", session.user_id, path.display());
        Ok(())
    }

    /// Load a session snapshot from disk (wakeup from hibernation)
    pub fn restore(&self, user_id: &str) -> std::io::Result<SessionSnapshot> {
        let path = self.snapshot_path(user_id);
        let data = std::fs::read(&path)?;
        let snapshot: SessionSnapshot = serde_json::from_slice(&data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        log::info!("Restored session for {} from {}", user_id, path.display());
        Ok(snapshot)
    }

    /// Check if a hibernated session exists
    pub fn has_snapshot(&self, user_id: &str) -> bool {
        self.snapshot_path(user_id).exists()
    }

    /// Delete a session snapshot
    pub fn delete_snapshot(&self, user_id: &str) -> std::io::Result<()> {
        let path = self.snapshot_path(user_id);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// List all hibernated session user IDs
    pub fn list_snapshots(&self) -> Vec<String> {
        std::fs::read_dir(&self.base_dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                name.strip_suffix(".session.json").map(|s| s.to_string())
            })
            .collect()
    }

    fn snapshot_path(&self, user_id: &str) -> PathBuf {
        self.base_dir.join(format!("{user_id}.session.json"))
    }
}
