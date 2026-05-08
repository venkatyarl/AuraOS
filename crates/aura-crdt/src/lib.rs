//! AuraOS Local-First CRDT Data Layer
//!
//! Pure-Rust conflict-free replicated data types for local-first sync
//! across AuraOS devices. No external CRDT libraries — built from
//! first principles for the AuraOS architecture.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use log::{debug, error, warn};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ============================================================
// Utilities
// ============================================================

/// Current timestamp in milliseconds since UNIX epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

// ============================================================
// Errors
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum CrdtError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Document ID mismatch: expected {expected}, got {got}")]
    DocIdMismatch { expected: String, got: String },
    #[error("Lock poisoned")]
    LockPoisoned,
    #[error("Document not found: {0}")]
    NotFound(String),
}

// ============================================================
// CRDT Types
// ============================================================

/// Last-Write-Wins Register — for simple values.
///
/// The value with the highest `timestamp` wins. Ties are broken
/// lexicographically by `actor` ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LwwRegister<T> {
    pub value: T,
    pub timestamp: u64,
    pub actor: String,
}

impl<T: Clone> LwwRegister<T> {
    pub fn new(value: T, actor: String) -> Self {
        Self {
            value,
            timestamp: now(),
            actor,
        }
    }

    pub fn with_timestamp(value: T, timestamp: u64, actor: String) -> Self {
        Self {
            value,
            timestamp,
            actor,
        }
    }

    /// Merge another register into this one using LWW semantics.
    pub fn merge(&mut self, other: &Self) {
        if other.timestamp > self.timestamp
            || (other.timestamp == self.timestamp && other.actor > self.actor)
        {
            self.value = other.value.clone();
            self.timestamp = other.timestamp;
            self.actor = other.actor.clone();
        }
    }
}

/// Grow-Only Set — for tags, collections that only grow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GSet<T: Eq + Hash> {
    pub elements: HashSet<T>,
}

impl<T: Eq + Hash + Clone> GSet<T> {
    pub fn new() -> Self {
        Self {
            elements: HashSet::new(),
        }
    }

    pub fn add(&mut self, element: T) {
        self.elements.insert(element);
    }

    pub fn contains(&self, element: &T) -> bool {
        self.elements.contains(element)
    }

    /// Union of both sets.
    pub fn merge(&mut self, other: &Self) {
        self.elements.extend(other.elements.iter().cloned());
    }
}

/// Observed-Removed Set — for collections with adds and removes.
///
/// Each added element is tagged with a unique identifier. Removes
/// tombstone the tags they have observed. Merge reconciles tags
/// and drops any that have been tombstoned.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ORSet<T: Eq + Hash + Clone> {
    /// value → list of unique add-tags
    pub elements: HashMap<T, Vec<String>>,
    /// removed tags
    pub tombstones: HashSet<String>,
}

impl<T: Eq + Hash + Clone> ORSet<T> {
    pub fn new() -> Self {
        Self {
            elements: HashMap::new(),
            tombstones: HashSet::new(),
        }
    }

    /// Add an element with a unique tag.
    pub fn add(&mut self, element: T, tag: String) {
        self.tombstones.remove(&tag);
        self.elements.entry(element).or_default().push(tag);
    }

    /// Remove an element by moving its tags to the tombstone set.
    pub fn remove(&mut self, element: &T) {
        if let Some(tags) = self.elements.remove(element) {
            self.tombstones.extend(tags);
        }
    }

    pub fn contains(&self, element: &T) -> bool {
        self.elements
            .get(element)
            .map_or(false, |tags| !tags.is_empty())
    }

    /// Merge another ORSet into this one.
    pub fn merge(&mut self, other: &Self) {
        // Merge tombstones
        self.tombstones.extend(other.tombstones.iter().cloned());

        // Merge elements from other
        for (element, tags) in &other.elements {
            let entry = self.elements.entry(element.clone()).or_default();
            for tag in tags {
                if !self.tombstones.contains(tag) && !entry.contains(tag) {
                    entry.push(tag.clone());
                }
            }
        }

        // Clean up fully tombstoned entries
        self.elements.retain(|_, tags| {
            tags.retain(|tag| !self.tombstones.contains(tag));
            !tags.is_empty()
        });
    }
}

/// CRDT Map — for key-value stores (settings, preferences, etc.).
///
/// Each key holds an `LwwRegister`, so individual entries merge
/// independently.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CRDTMap<K: Eq + Hash, V> {
    pub entries: HashMap<K, LwwRegister<V>>,
}

impl<K: Eq + Hash + Clone, V: Clone> CRDTMap<K, V> {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Set a key with the current timestamp.
    pub fn set(&mut self, key: K, value: V, actor: String) {
        let reg = LwwRegister::new(value, actor);
        self.entries.insert(key, reg);
    }

    /// Set a key with an explicit timestamp (used when applying
    /// remote changes).
    pub fn set_with_timestamp(&mut self, key: K, value: V, timestamp: u64, actor: String) {
        let new_reg = LwwRegister {
            value,
            timestamp,
            actor,
        };
        match self.entries.get_mut(&key) {
            Some(existing) => existing.merge(&new_reg),
            None => {
                self.entries.insert(key, new_reg);
            }
        }
    }

    pub fn get(&self, key: &K) -> Option<&LwwRegister<V>> {
        self.entries.get(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<LwwRegister<V>> {
        self.entries.remove(key)
    }

    /// Merge another map into this one, entry-by-entry using LWW.
    pub fn merge(&mut self, other: &Self) {
        for (key, other_reg) in &other.entries {
            match self.entries.get_mut(key) {
                Some(self_reg) => self_reg.merge(other_reg),
                None => {
                    self.entries.insert(key.clone(), other_reg.clone());
                }
            }
        }
    }
}

/// Grow-Only Counter — for counts, metrics.
///
/// Each actor increments their own counter. The total value is the
/// sum across all actors. Merge takes the maximum per-actor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GCounter {
    /// actor → count
    pub counts: HashMap<String, u64>,
}

impl GCounter {
    pub fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    pub fn increment(&mut self, actor: String, delta: u64) {
        *self.counts.entry(actor).or_insert(0) += delta;
    }

    pub fn value(&self) -> u64 {
        self.counts.values().sum()
    }

    /// Merge another counter, taking the max per actor.
    pub fn merge(&mut self, other: &Self) {
        for (actor, count) in &other.counts {
            let entry = self.counts.entry(actor.clone()).or_insert(0);
            *entry = (*entry).max(*count);
        }
    }
}

// ============================================================
// File Metadata
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub path: String,
    pub size: u64,
    pub modified: u64,
    pub checksum: String,
    pub tags: Vec<String>,
}

// ============================================================
// Document Data
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DocumentData {
    Settings(CRDTMap<String, Value>),
    FileMeta(CRDTMap<String, FileMetadata>),
    KnowledgeGraph(CRDTMap<String, Value>),
    ProjectState(CRDTMap<String, Value>),
    Raw(Value),
}

impl DocumentData {
    /// Merge another document data into this one.
    pub fn merge(&mut self, other: &Self) {
        match (self, other) {
            (DocumentData::Settings(a), DocumentData::Settings(b)) => a.merge(b),
            (DocumentData::FileMeta(a), DocumentData::FileMeta(b)) => a.merge(b),
            (DocumentData::KnowledgeGraph(a), DocumentData::KnowledgeGraph(b)) => a.merge(b),
            (DocumentData::ProjectState(a), DocumentData::ProjectState(b)) => a.merge(b),
            (DocumentData::Raw(a), DocumentData::Raw(b)) => {
                // Raw documents are overwritten entirely on merge.
                *a = b.clone();
            }
            // Cross-type merges are a no-op in practice.
            _ => {}
        }
    }
}

// ============================================================
// Sync Types
// ============================================================

/// A single change within a sync message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    /// JSON path or key within the document.
    pub path: String,
    pub value: Value,
    pub timestamp: u64,
    pub actor: String,
}

/// Message exchanged between peers to synchronize a document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncMessage {
    pub doc_id: String,
    pub from_actor: String,
    /// The sender's vector clock for this document.
    pub vector_clock: HashMap<String, u64>,
    pub changes: Vec<Change>,
}

// ============================================================
// Aura Document
// ============================================================

/// The top-level CRDT document that AuraOS services use.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraDocument {
    pub doc_id: String,
    pub doc_type: String,
    pub version: u64,
    pub created_at: u64,
    pub modified_at: u64,
    /// device_ids that have contributed
    pub actors: Vec<String>,
    pub data: DocumentData,
}

impl AuraDocument {
    pub fn new(doc_id: String, doc_type: String, data: DocumentData) -> Self {
        let t = now();
        Self {
            doc_id,
            doc_type,
            version: 1,
            created_at: t,
            modified_at: t,
            actors: Vec::new(),
            data,
        }
    }

    /// Bump metadata on mutation.
    pub fn touch(&mut self, actor: &str) {
        self.modified_at = now();
        self.version += 1;
        let actor = actor.to_string();
        if !self.actors.contains(&actor) {
            self.actors.push(actor);
        }
    }

    /// Load a document from disk, or create a new one if it doesn't exist.
    pub fn load_or_create(doc_id: &str, doc_type: &str) -> Result<Self, CrdtError> {
        let path = doc_path(doc_id);
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            let mut doc: AuraDocument = serde_json::from_str(&content)?;
            doc.doc_id = doc_id.to_string();
            doc.doc_type = doc_type.to_string();
            Ok(doc)
        } else {
            let data = match doc_type {
                "settings" => DocumentData::Settings(CRDTMap::new()),
                "file_meta" => DocumentData::FileMeta(CRDTMap::new()),
                "knowledge" => DocumentData::KnowledgeGraph(CRDTMap::new()),
                "project" => DocumentData::ProjectState(CRDTMap::new()),
                _ => DocumentData::Raw(Value::Object(serde_json::Map::new())),
            };
            Ok(Self::new(doc_id.to_string(), doc_type.to_string(), data))
        }
    }

    /// Save the document to disk atomically.
    pub fn save(&self) -> Result<(), CrdtError> {
        let path = doc_path(&self.doc_id);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        atomic_write(&path, &content)?;
        debug!("Saved document {}", self.doc_id);
        Ok(())
    }

    /// Merge remote changes from a sync message.
    pub fn merge_from_peer(&mut self, msg: &SyncMessage) -> Result<bool, CrdtError> {
        if msg.doc_id != self.doc_id {
            return Err(CrdtError::DocIdMismatch {
                expected: self.doc_id.clone(),
                got: msg.doc_id.clone(),
            });
        }

        let mut changed = false;

        for change in &msg.changes {
            if self.is_change_applied(change) {
                continue;
            }
            if self.apply_change(change) {
                changed = true;
            }
        }

        if changed {
            self.touch(&msg.from_actor);
            self.save()?;
            self.notify_subscribers();
        }

        Ok(changed)
    }

    /// Check whether a change is already reflected in current state.
    fn is_change_applied(&self, change: &Change) -> bool {
        match &self.data {
            DocumentData::Settings(map)
            | DocumentData::KnowledgeGraph(map)
            | DocumentData::ProjectState(map) => {
                if let Some(reg) = map.get(&change.path) {
                    if reg.timestamp > change.timestamp {
                        return true;
                    }
                    if reg.timestamp == change.timestamp && reg.actor >= change.actor {
                        return true;
                    }
                }
            }
            DocumentData::FileMeta(map) => {
                if let Some(reg) = map.get(&change.path) {
                    if reg.timestamp > change.timestamp {
                        return true;
                    }
                    if reg.timestamp == change.timestamp && reg.actor >= change.actor {
                        return true;
                    }
                }
            }
            DocumentData::Raw(_) => {}
        }
        false
    }

    /// Apply a single change to the document data.
    fn apply_change(&mut self, change: &Change) -> bool {
        match &mut self.data {
            DocumentData::Settings(map) => {
                map.set_with_timestamp(
                    change.path.clone(),
                    change.value.clone(),
                    change.timestamp,
                    change.actor.clone(),
                );
                true
            }
            DocumentData::FileMeta(map) => {
                if let Ok(value) = serde_json::from_value::<FileMetadata>(change.value.clone()) {
                    map.set_with_timestamp(
                        change.path.clone(),
                        value,
                        change.timestamp,
                        change.actor.clone(),
                    );
                    true
                } else {
                    warn!("Failed to deserialize FileMetadata for change {}", change.path);
                    false
                }
            }
            DocumentData::KnowledgeGraph(map) => {
                map.set_with_timestamp(
                    change.path.clone(),
                    change.value.clone(),
                    change.timestamp,
                    change.actor.clone(),
                );
                true
            }
            DocumentData::ProjectState(map) => {
                map.set_with_timestamp(
                    change.path.clone(),
                    change.value.clone(),
                    change.timestamp,
                    change.actor.clone(),
                );
                true
            }
            DocumentData::Raw(value) => {
                if let Some(obj) = value.as_object_mut() {
                    obj.insert(change.path.clone(), change.value.clone());
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Generate a sync message representing the current document state.
    pub fn to_sync_msg(&self, from_actor: &str) -> SyncMessage {
        let mut changes = Vec::new();

        match &self.data {
            DocumentData::Settings(map)
            | DocumentData::KnowledgeGraph(map)
            | DocumentData::ProjectState(map) => {
                for (key, reg) in &map.entries {
                    changes.push(Change {
                        path: key.clone(),
                        value: serde_json::to_value(&reg.value).unwrap_or(Value::Null),
                        timestamp: reg.timestamp,
                        actor: reg.actor.clone(),
                    });
                }
            }
            DocumentData::FileMeta(map) => {
                for (key, reg) in &map.entries {
                    changes.push(Change {
                        path: key.clone(),
                        value: serde_json::to_value(&reg.value).unwrap_or(Value::Null),
                        timestamp: reg.timestamp,
                        actor: reg.actor.clone(),
                    });
                }
            }
            DocumentData::Raw(value) => {
                changes.push(Change {
                    path: String::new(),
                    value: value.clone(),
                    timestamp: self.modified_at,
                    actor: self
                        .actors
                        .last()
                        .cloned()
                        .unwrap_or_else(|| "unknown".to_string()),
                });
            }
        }

        SyncMessage {
            doc_id: self.doc_id.clone(),
            from_actor: from_actor.to_string(),
            vector_clock: HashMap::new(),
            changes,
        }
    }

    /// Subscribe to changes on a document by ID.
    pub fn subscribe<F>(doc_id: &str, callback: F) -> Result<SubscriptionHandle, CrdtError>
    where
        F: Fn(&AuraDocument) + Send + Sync + 'static,
    {
        let mut subs = subscribers().lock().map_err(|_| CrdtError::LockPoisoned)?;
        let id = next_subscriber_id();
        subs.entry(doc_id.to_string())
            .or_default()
            .insert(id, Arc::new(callback));
        Ok(SubscriptionHandle {
            doc_id: doc_id.to_string(),
            id,
        })
    }

    /// Unsubscribe from a document.
    pub fn unsubscribe(handle: &SubscriptionHandle) -> Result<(), CrdtError> {
        let mut subs = subscribers().lock().map_err(|_| CrdtError::LockPoisoned)?;
        if let Some(list) = subs.get_mut(&handle.doc_id) {
            list.remove(&handle.id);
        }
        Ok(())
    }

    /// Notify all subscribers for this document.
    pub(crate) fn notify_subscribers(&self) {
        if let Ok(subs) = subscribers().lock() {
            if let Some(list) = subs.get(&self.doc_id) {
                for cb in list.values() {
                    cb(self);
                }
            }
        }
    }
}

/// Handle returned by `AuraDocument::subscribe`. Dropping does **not**
/// automatically unsubscribe — call `AuraDocument::unsubscribe` explicitly.
#[derive(Debug, Clone)]
pub struct SubscriptionHandle {
    pub doc_id: String,
    pub id: u64,
}

// ============================================================
// Persistence Helpers
// ============================================================

/// Directory where CRDT documents are persisted.
pub fn crdt_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/auraos/crdt")
}

fn doc_path(doc_id: &str) -> PathBuf {
    crdt_dir().join(format!("{}.json", doc_id))
}

/// Atomic write: write to a temp file, `fsync`, then `rename`.
pub fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)?;
    Ok(())
}

/// Load all `.json` documents from the CRDT directory.
pub fn load_all_documents() -> Result<Vec<AuraDocument>, CrdtError> {
    let dir = crdt_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut docs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let content = fs::read_to_string(&path)?;
            match serde_json::from_str::<AuraDocument>(&content) {
                Ok(doc) => docs.push(doc),
                Err(e) => warn!("Failed to parse {:?}: {}", path, e),
            }
        }
    }
    Ok(docs)
}

// ============================================================
// Sync Engine
// ============================================================

/// Orchestrates sync between peers using vector clocks.
///
/// Tracks:
/// - `document_clocks` — our merged view of each document (doc_id → actor → ts)
/// - `peer_clocks` — what we believe each peer has already seen
///   (peer_actor → doc_id → actor → ts)
pub struct SyncEngine {
    document_clocks: Arc<Mutex<HashMap<String, HashMap<String, u64>>>>,
    peer_clocks: Arc<Mutex<HashMap<String, HashMap<String, HashMap<String, u64>>>>>,
}

impl Default for SyncEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncEngine {
    pub fn new() -> Self {
        Self {
            document_clocks: Arc::new(Mutex::new(HashMap::new())),
            peer_clocks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Produce a sync message for a specific peer, filtering out changes
    /// the peer is already known to have.
    pub fn create_sync_message(
        &self,
        doc: &AuraDocument,
        peer_actor: &str,
    ) -> Result<SyncMessage, CrdtError> {
        let peers = self.peer_clocks.lock().map_err(|_| CrdtError::LockPoisoned)?;
        let peer_doc_clock = peers
            .get(peer_actor)
            .and_then(|m| m.get(&doc.doc_id))
            .cloned()
            .unwrap_or_default();

        let mut msg = doc.to_sync_msg(peer_actor);

        // Only send changes newer than what the peer has seen.
        msg.changes.retain(|change| {
            let known_ts = peer_doc_clock.get(&change.actor).copied().unwrap_or(0);
            change.timestamp > known_ts
        });

        // Attach our vector clock for this document.
        msg.vector_clock = self.get_document_clock(&doc.doc_id)?;
        Ok(msg)
    }

    /// Apply an incoming sync message and update clocks.
    pub fn apply_sync_message(
        &self,
        doc: &mut AuraDocument,
        msg: &SyncMessage,
    ) -> Result<bool, CrdtError> {
        let changed = doc.merge_from_peer(msg)?;

        if changed {
            // Update our document clock with all change timestamps.
            let mut doc_clocks = self
                .document_clocks
                .lock()
                .map_err(|_| CrdtError::LockPoisoned)?;
            let clock = doc_clocks.entry(doc.doc_id.clone()).or_default();
            for change in &msg.changes {
                let entry = clock.entry(change.actor.clone()).or_insert(0);
                *entry = (*entry).max(change.timestamp);
            }
            // Also merge the peer's vector clock.
            for (actor, ts) in &msg.vector_clock {
                let entry = clock.entry(actor.clone()).or_insert(0);
                *entry = (*entry).max(*ts);
            }

            // Remember what this peer told us they have.
            drop(doc_clocks);
            let mut peers = self
                .peer_clocks
                .lock()
                .map_err(|_| CrdtError::LockPoisoned)?;
            let peer_doc = peers.entry(msg.from_actor.clone()).or_default();
            let peer_clock = peer_doc.entry(doc.doc_id.clone()).or_default();
            for (actor, ts) in &msg.vector_clock {
                let entry = peer_clock.entry(actor.clone()).or_insert(0);
                *entry = (*entry).max(*ts);
            }
            // Also record that the peer has the changes they just sent.
            for change in &msg.changes {
                let entry = peer_clock.entry(change.actor.clone()).or_insert(0);
                *entry = (*entry).max(change.timestamp);
            }
        }

        Ok(changed)
    }

    /// Get our current vector clock for a document.
    pub fn get_document_clock(&self, doc_id: &str) -> Result<HashMap<String, u64>, CrdtError> {
        let clocks = self
            .document_clocks
            .lock()
            .map_err(|_| CrdtError::LockPoisoned)?;
        Ok(clocks.get(doc_id).cloned().unwrap_or_default())
    }

    /// Manually update the clock for a document/actor.
    pub fn update_document_clock(
        &self,
        doc_id: &str,
        actor: &str,
        timestamp: u64,
    ) -> Result<(), CrdtError> {
        let mut clocks = self
            .document_clocks
            .lock()
            .map_err(|_| CrdtError::LockPoisoned)?;
        let clock = clocks.entry(doc_id.to_string()).or_default();
        let entry = clock.entry(actor.to_string()).or_insert(0);
        *entry = (*entry).max(timestamp);
        Ok(())
    }
}

// ============================================================
// Subscription Internals
// ============================================================

type Callback = Arc<dyn Fn(&AuraDocument) + Send + Sync>;

static SUBSCRIBERS: OnceLock<Mutex<HashMap<String, HashMap<u64, Callback>>>> = OnceLock::new();
static SUBSCRIBER_ID: OnceLock<Mutex<u64>> = OnceLock::new();

fn subscribers() -> &'static Mutex<HashMap<String, HashMap<u64, Callback>>> {
    SUBSCRIBERS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn next_subscriber_id() -> u64 {
    let mut id = SUBSCRIBER_ID
        .get_or_init(|| Mutex::new(0))
        .lock()
        .unwrap();
    *id += 1;
    *id
}

// ============================================================
// Document Store
// ============================================================

/// In-memory store for active documents with optional auto-save.
pub struct DocumentStore {
    documents: Arc<Mutex<HashMap<String, Arc<RwLock<AuraDocument>>>>>,
}

impl Default for DocumentStore {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentStore {
    pub fn new() -> Self {
        // Ensure subscriber table is initialized.
        let _ = subscribers();
        Self {
            documents: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Load or create a document and keep it in memory.
    pub fn load_or_create(
        &self,
        doc_id: &str,
        doc_type: &str,
    ) -> Result<Arc<RwLock<AuraDocument>>, CrdtError> {
        let mut store = self
            .documents
            .lock()
            .map_err(|_| CrdtError::LockPoisoned)?;
        if let Some(doc) = store.get(doc_id) {
            return Ok(doc.clone());
        }
        let doc = AuraDocument::load_or_create(doc_id, doc_type)?;
        let arc = Arc::new(RwLock::new(doc));
        store.insert(doc_id.to_string(), arc.clone());
        Ok(arc)
    }

    pub fn get(&self, doc_id: &str) -> Option<Arc<RwLock<AuraDocument>>> {
        let store = self.documents.lock().ok()?;
        store.get(doc_id).cloned()
    }

    /// Save all in-memory documents to disk.
    pub fn save_all(&self) -> Result<(), CrdtError> {
        let store = self
            .documents
            .lock()
            .map_err(|_| CrdtError::LockPoisoned)?;
        for (_, doc_arc) in store.iter() {
            if let Ok(doc) = doc_arc.read() {
                doc.save()?;
            }
        }
        Ok(())
    }

    /// Spawn a background thread that auto-saves all documents every 30 s.
    ///
    /// The returned handle can be ignored; the thread runs until the
    /// process exits.
    pub fn start_auto_save(&self) -> thread::JoinHandle<()> {
        let docs = self.documents.clone();
        thread::spawn(move || loop {
            thread::sleep(Duration::from_secs(30));
            // Collect Arcs first so we don't hold the store lock while saving.
            let to_save: Vec<Arc<RwLock<AuraDocument>>> = {
                if let Ok(store) = docs.lock() {
                    store.values().cloned().collect()
                } else {
                    continue;
                }
            };
            for doc_arc in to_save {
                if let Ok(doc) = doc_arc.read() {
                    if let Err(e) = doc.save() {
                        error!("Auto-save failed for {}: {}", doc.doc_id, e);
                    }
                }
            }
        })
    }
}

// ============================================================
// Tests
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lww_register_merge() {
        let mut a = LwwRegister::with_timestamp(42, 100, "device-a".to_string());
        let b = LwwRegister::with_timestamp(99, 200, "device-b".to_string());
        a.merge(&b);
        assert_eq!(a.value, 99);
        assert_eq!(a.timestamp, 200);

        // Tiebreak by actor
        let mut c = LwwRegister::with_timestamp(1, 300, "device-c".to_string());
        let d = LwwRegister::with_timestamp(2, 300, "device-d".to_string());
        c.merge(&d);
        assert_eq!(c.value, 2);
    }

    #[test]
    fn gset_merge() {
        let mut a = GSet::new();
        a.add("x");
        a.add("y");

        let mut b = GSet::new();
        b.add("y");
        b.add("z");

        a.merge(&b);
        assert!(a.contains(&"x"));
        assert!(a.contains(&"y"));
        assert!(a.contains(&"z"));
    }

    #[test]
    fn orset_merge() {
        let mut a = ORSet::new();
        a.add("apple", "tag1".to_string());
        a.add("banana", "tag2".to_string());

        let mut b = ORSet::new();
        b.add("apple", "tag3".to_string());
        // b observes banana (with the same tag) then removes it.
        b.add("banana", "tag2".to_string());
        b.remove(&"banana");

        a.merge(&b);
        assert!(a.contains(&"apple"));
        assert!(!a.contains(&"banana"));
    }

    #[test]
    fn crdt_map_merge() {
        let mut a = CRDTMap::new();
        a.set("theme".to_string(), Value::String("dark".into()), "a".into());

        let mut b = CRDTMap::new();
        b.set_with_timestamp(
            "theme".to_string(),
            Value::String("light".into()),
            now() + 1000,
            "b".into(),
        );

        a.merge(&b);
        assert_eq!(
            a.get(&"theme".to_string()).unwrap().value,
            Value::String("light".into())
        );
    }

    #[test]
    fn gcounter_merge() {
        let mut a = GCounter::new();
        a.increment("a".into(), 3);

        let mut b = GCounter::new();
        b.increment("a".into(), 5);
        b.increment("b".into(), 2);

        a.merge(&b);
        assert_eq!(a.value(), 7); // max(3,5) + 2
    }

    #[test]
    fn document_roundtrip() {
        let mut doc = AuraDocument::new(
            "test-doc".into(),
            "settings".into(),
            DocumentData::Settings(CRDTMap::new()),
        );
        if let DocumentData::Settings(ref mut map) = doc.data {
            map.set("key".into(), Value::String("val".into()), "me".into());
        }
        doc.save().unwrap();

        let loaded = AuraDocument::load_or_create("test-doc", "settings").unwrap();
        assert_eq!(loaded.doc_id, "test-doc");
        if let DocumentData::Settings(ref map) = loaded.data {
            assert_eq!(
                map.get(&"key".into()).unwrap().value,
                Value::String("val".into())
            );
        }

        // Cleanup
        let _ = fs::remove_file(doc_path("test-doc"));
    }

    #[test]
    fn sync_message_filtering() {
        let mut doc = AuraDocument::new(
            "sync-doc".into(),
            "settings".into(),
            DocumentData::Settings(CRDTMap::new()),
        );
        if let DocumentData::Settings(ref mut map) = doc.data {
            map.set_with_timestamp("a".into(), Value::String("1".into()), 100, "x".into());
            map.set_with_timestamp("b".into(), Value::String("2".into()), 200, "x".into());
        }

        let engine = SyncEngine::new();

        // First sync to peer "p" — should send both changes.
        let msg1 = engine.create_sync_message(&doc, "p").unwrap();
        assert_eq!(msg1.changes.len(), 2);

        // Apply the message to an empty document so the engine learns the clock.
        let mut empty_doc = AuraDocument::new(
            "sync-doc".into(),
            "settings".into(),
            DocumentData::Settings(CRDTMap::new()),
        );
        engine.apply_sync_message(&mut empty_doc, &msg1).unwrap();

        // Second sync — peer already has everything.
        let msg2 = engine.create_sync_message(&doc, "p").unwrap();
        assert!(msg2.changes.is_empty());
    }
}
