//! Particle Store — in-memory store with disk persistence
//!
//! Phase 1: JSON on disk (simple, works on Ubuntu)
//! Phase 4: DEFS block device (native AuraOS kernel)

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use crate::particle::{Particle, ParticleKind, TrustZone};
use crate::DefsError;

pub struct ParticleStore {
    /// All particles indexed by ID
    particles: HashMap<String, Particle>,
    /// Parent → children index for fast directory listing
    children_index: HashMap<Option<String>, Vec<String>>,
    /// Tag index: "key:value" → particle IDs
    tag_index: HashMap<String, Vec<String>>,
    /// Persistence path (None = in-memory only)
    persist_path: Option<PathBuf>,
    /// Current owner (user identity)
    owner: String,
}

impl ParticleStore {
    /// Create an in-memory store
    pub fn new(owner: impl Into<String>) -> Self {
        let mut store = Self {
            particles: HashMap::new(),
            children_index: HashMap::new(),
            tag_index: HashMap::new(),
            persist_path: None,
            owner: owner.into(),
        };
        store.init_root();
        store
    }

    /// Create a persistent store backed by a directory
    pub fn with_persistence(owner: impl Into<String>, path: impl AsRef<Path>) -> Result<Self, DefsError> {
        let path = path.as_ref().to_path_buf();
        std::fs::create_dir_all(&path)
            .map_err(|e| DefsError::Io(e.to_string()))?;

        let mut store = Self::new(owner);
        store.persist_path = Some(path.clone());

        // Load existing particles from disk
        let index_path = path.join("index.json");
        if index_path.exists() {
            store.load_from_disk(&index_path)?;
        }

        Ok(store)
    }

    /// Initialize root collection
    fn init_root(&mut self) {
        let root = Particle::new_collection("", self.owner.clone());
        let root_id = "root".to_string();
        let mut root = root;
        root.id = root_id.clone();
        self.particles.insert(root_id.clone(), root);
        self.children_index.entry(None).or_default();
    }

    /// Insert a new particle
    pub fn insert(&mut self, mut particle: Particle) -> Result<String, DefsError> {
        let id = particle.id.clone();

        // Update indexes
        let parent_key = particle.parent_id.clone();
        self.children_index
            .entry(parent_key)
            .or_default()
            .push(id.clone());

        for tag in &particle.tags {
            let tag_key = format!("{}:{}", tag.key, tag.value);
            self.tag_index
                .entry(tag_key)
                .or_default()
                .push(id.clone());
        }

        self.particles.insert(id.clone(), particle);

        if self.persist_path.is_some() {
            self.flush()?;
        }

        Ok(id)
    }

    /// Get a particle by ID
    pub fn get(&self, id: &str) -> Option<&Particle> {
        self.particles.get(id).filter(|p| !p.decayed)
    }

    /// Get a mutable particle by ID
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Particle> {
        self.particles.get_mut(id).filter(|p| !p.decayed)
    }

    /// List children of a collection
    pub fn children(&self, parent_id: Option<&str>) -> Vec<&Particle> {
        let key = parent_id.map(|s| s.to_string());
        self.children_index
            .get(&key)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.particles.get(id))
                    .filter(|p| !p.decayed)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Resolve a path like "/apps/terminal" to a particle
    pub fn resolve_path(&self, path: &str) -> Option<&Particle> {
        let parts: Vec<&str> = path
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();

        let mut current_id: Option<String> = Some("root".to_string());

        if parts.is_empty() {
            return self.particles.get("root");
        }

        for part in &parts {
            let parent_key = current_id.clone();
            let children = self.children_index.get(&parent_key)?;

            let found = children.iter().find_map(|id| {
                let p = self.particles.get(id)?;
                if p.name == *part && !p.decayed {
                    Some(id.clone())
                } else {
                    None
                }
            })?;

            current_id = Some(found);
        }

        current_id.and_then(|id| self.particles.get(&id))
    }

    /// Search particles by tag
    pub fn search_by_tag(&self, key: &str, value: &str) -> Vec<&Particle> {
        let tag_key = format!("{key}:{value}");
        self.tag_index
            .get(&tag_key)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.particles.get(id))
                    .filter(|p| !p.decayed)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Search particles by name (substring)
    pub fn search_by_name(&self, query: &str) -> Vec<&Particle> {
        let q = query.to_lowercase();
        self.particles
            .values()
            .filter(|p| !p.decayed && p.name.to_lowercase().contains(&q))
            .collect()
    }

    /// Soft-delete a particle (decay model — not actually removed)
    pub fn decay(&mut self, id: &str) -> Result<(), DefsError> {
        let p = self.particles.get_mut(id)
            .ok_or_else(|| DefsError::NotFound(id.to_string()))?;
        p.decayed = true;
        if self.persist_path.is_some() {
            self.flush()?;
        }
        Ok(())
    }

    /// Create a path hierarchy (like mkdir -p)
    pub fn make_path(&mut self, path: &str, owner: &str) -> Result<String, DefsError> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let mut current_id = "root".to_string();

        for part in parts {
            let parent_key = Some(current_id.clone());
            let existing = self.children_index
                .get(&parent_key)
                .and_then(|ids| {
                    ids.iter().find(|id| {
                        self.particles.get(*id)
                            .map(|p| p.name == part && !p.decayed)
                            .unwrap_or(false)
                    }).cloned()
                });

            current_id = if let Some(id) = existing {
                id
            } else {
                let mut col = Particle::new_collection(part, owner);
                col.parent_id = Some(current_id.clone());
                self.insert(col)?
            };
        }

        Ok(current_id)
    }

    /// Total number of live particles
    pub fn count(&self) -> usize {
        self.particles.values().filter(|p| !p.decayed).count()
    }

    /// Flush all particles to disk as JSON
    fn flush(&self) -> Result<(), DefsError> {
        let path = self.persist_path.as_ref().unwrap();
        let index_path = path.join("index.json");
        let json = serde_json::to_string_pretty(&self.particles)
            .map_err(|e| DefsError::Serialization(e.to_string()))?;
        std::fs::write(&index_path, json)
            .map_err(|e| DefsError::Io(e.to_string()))?;
        Ok(())
    }

    /// Load particles from disk
    fn load_from_disk(&mut self, index_path: &Path) -> Result<(), DefsError> {
        let json = std::fs::read_to_string(index_path)
            .map_err(|e| DefsError::Io(e.to_string()))?;
        let particles: HashMap<String, Particle> = serde_json::from_str(&json)
            .map_err(|e| DefsError::Serialization(e.to_string()))?;

        // Rebuild indexes
        for (id, particle) in particles {
            let parent_key = particle.parent_id.clone();
            self.children_index
                .entry(parent_key)
                .or_default()
                .push(id.clone());

            for tag in &particle.tags {
                let tag_key = format!("{}:{}", tag.key, tag.value);
                self.tag_index
                    .entry(tag_key)
                    .or_default()
                    .push(id.clone());
            }

            self.particles.insert(id, particle);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::particle::Particle;

    #[test]
    fn insert_and_retrieve() {
        let mut store = ParticleStore::new("venkat");
        let p = Particle::from_text("hello.txt", "hello", "venkat");
        let id = store.insert(p).unwrap();
        assert!(store.get(&id).is_some());
        assert_eq!(store.get(&id).unwrap().name, "hello.txt");
    }

    #[test]
    fn resolve_path() {
        let mut store = ParticleStore::new("venkat");
        store.make_path("/apps/terminal", "venkat").unwrap();
        let apps = store.resolve_path("/apps");
        assert!(apps.is_some());
        let terminal = store.resolve_path("/apps/terminal");
        assert!(terminal.is_some());
    }

    #[test]
    fn decay_removes_from_results() {
        let mut store = ParticleStore::new("venkat");
        let p = Particle::from_text("temp.txt", "temp", "venkat");
        let id = store.insert(p).unwrap();
        store.decay(&id).unwrap();
        assert!(store.get(&id).is_none());
    }

    #[test]
    fn search_by_tag() {
        let mut store = ParticleStore::new("venkat");
        let mut p = Particle::from_text("report.txt", "revenue...", "venkat");
        p.tag("topic", "finance", 0.9);
        store.insert(p).unwrap();
        let results = store.search_by_tag("topic", "finance");
        assert_eq!(results.len(), 1);
    }
}
