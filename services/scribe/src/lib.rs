//! AuraOS Scribe — Activity Logger & Summarization Engine
//!
//! Phase 11: Auto-Documentation / Context Recovery.
//! Logs user activity from the bus and provides natural-language
//! summarization / search over historical context.

use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike, Weekday};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

// ------------------------------------------------------------------
// Errors
// ------------------------------------------------------------------

#[derive(Debug, Error)]
pub enum ScribeError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("encryption error: {0}")]
    Encrypt(String),
}

// ------------------------------------------------------------------
// Data types
// ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub timestamp: u64,
    pub session_id: String,
    pub event_type: String,
    pub source: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub name: String,
    pub path: Option<String>,
    pub time_spent_secs: u64,
    pub files_touched: Vec<String>,
    pub commands_run: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaySummary {
    pub date: String,
    pub projects: Vec<ProjectSummary>,
    pub total_active_hours: f32,
    pub apps_used: Vec<(String, u64)>, // app_name, seconds
    pub key_files: Vec<String>,
}

// ------------------------------------------------------------------
// Utilities
// ------------------------------------------------------------------

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn scribe_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/auraos/scribe")
}

fn generate_session_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("sess-{}-{}-{}", now_secs(), std::process::id(), n)
}

// ------------------------------------------------------------------
// AES-256-GCM encryption with Argon2id key derivation.
// ------------------------------------------------------------------

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{Algorithm, Argon2, Version, Params};

fn derive_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .expect("argon2 hash failed");
    key
}

fn encrypt(data: &[u8], password: &str) -> Result<String, ScribeError> {
    use rand::rngs::OsRng;
    use rand::RngCore;

    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let key = derive_key(password, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| ScribeError::Encrypt(format!("aes key init: {:?}", e)))?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, data)
        .map_err(|e| ScribeError::Encrypt(format!("aes encrypt: {:?}", e)))?;

    let mut out = Vec::with_capacity(salt.len() + nonce_bytes.len() + ciphertext.len());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);

    Ok(hex_encode(&out))
}

fn decrypt(hex_str: &str, password: &str) -> Result<Vec<u8>, ScribeError> {
    let bytes = hex_decode(hex_str)
        .ok_or_else(|| ScribeError::Encrypt("invalid hex".to_string()))?;

    if bytes.len() < 16 + 12 + 16 {
        return Err(ScribeError::Encrypt("ciphertext too short".to_string()));
    }

    let salt = &bytes[0..16];
    let nonce_bytes = &bytes[16..28];
    let ciphertext = &bytes[28..];

    let key = derive_key(password, salt);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| ScribeError::Encrypt(format!("aes key init: {:?}", e)))?;
    let nonce = Nonce::from_slice(nonce_bytes);

    match cipher.decrypt(nonce, ciphertext) {
        Ok(plain) => Ok(plain),
        Err(_) => {
            if std::env::var("AURA_SCRIBE_LEGACY_ENCRYPT")
                .map(|s| s == "1")
                .unwrap_or(false)
            {
                Ok(xor_crypt(&bytes, password))
            } else {
                Err(ScribeError::Encrypt("decryption failed".to_string()))
            }
        }
    }
}

// ------------------------------------------------------------------
// Legacy XOR cipher (kept for backward compatibility reading).
// ------------------------------------------------------------------

fn derive_keystream(password: &str, length: usize) -> Vec<u8> {
    let mut key = Vec::with_capacity(length);
    let mut hash = 0u64;
    for b in password.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as u64);
    }
    for _ in 0..length {
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        key.push((hash >> 24) as u8);
    }
    key
}

fn xor_crypt(data: &[u8], password: &str) -> Vec<u8> {
    let keystream = derive_keystream(password, data.len());
    data.iter()
        .zip(keystream.iter())
        .map(|(a, b)| a ^ b)
        .collect()
}

fn hex_encode(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        let byte = u8::from_str_radix(&s[i..i + 2], 16).ok()?;
        bytes.push(byte);
    }
    Some(bytes)
}

// ------------------------------------------------------------------
// Privacy controls
// ------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct PrivacyConfig {
    pub enabled: bool,
    pub exclude_apps: HashSet<String>,
    pub exclude_paths: Vec<String>,
    pub encrypt: bool,
    pub password: Option<String>,
}

impl PrivacyConfig {
    pub fn from_env() -> Self {
        let enabled = std::env::var("AURA_SCRIBE_ENABLED")
            .map(|s| !matches!(s.as_str(), "false" | "0" | "no" | "off"))
            .unwrap_or(true);

        let exclude_apps: HashSet<String> = std::env::var("AURA_SCRIBE_EXCLUDE_APPS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        let exclude_paths: Vec<String> = std::env::var("AURA_SCRIBE_EXCLUDE_PATHS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let encrypt = std::env::var("AURA_SCRIBE_ENCRYPT")
            .map(|s| matches!(s.as_str(), "true" | "1" | "yes" | "on"))
            .unwrap_or(false);

        let password = std::env::var("AURA_SCRIBE_PASSWORD").ok();

        Self {
            enabled,
            exclude_apps,
            exclude_paths,
            encrypt,
            password,
        }
    }

    /// Returns true if this event should be excluded from the log.
    pub fn should_exclude(&self, source: &str, payload: &Value) -> bool {
        if !self.enabled {
            return true;
        }

        if let Some(app) = payload.get("app").and_then(|v| v.as_str()) {
            if self.exclude_apps.contains(&app.to_lowercase()) {
                return true;
            }
        }

        if let Some(title) = payload.get("window_title").and_then(|v| v.as_str()) {
            for app in &self.exclude_apps {
                if title.to_lowercase().contains(app) {
                    return true;
                }
            }
        }

        if let Some(path) = payload.get("path").and_then(|v| v.as_str()) {
            for ex in &self.exclude_paths {
                if path.contains(ex) {
                    return true;
                }
            }
        }

        if let Some(cmd) = payload.get("command").and_then(|v| v.as_str()) {
            let cmd_lower = cmd.to_lowercase();
            for app in &self.exclude_apps {
                if cmd_lower.contains(app) {
                    return true;
                }
            }
        }

        if self.exclude_apps.contains(&source.to_lowercase()) {
            return true;
        }

        false
    }
}

// ------------------------------------------------------------------
// Project detection
// ------------------------------------------------------------------

fn detect_project(path: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?i)(?:^|/)(?:work|projects|src|repos)/([^/]+)").unwrap()
    });

    if let Some(caps) = re.captures(path) {
        return caps.get(1).map(|m| m.as_str().to_string());
    }

    let p = Path::new(path);
    if p.exists() {
        let mut current = p.parent();
        while let Some(dir) = current {
            if dir.join(".git").is_dir() {
                return dir
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .filter(|s| !s.is_empty());
            }
            current = dir.parent();
        }
    }

    p.parent()
        .and_then(|parent| parent.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
}

fn detect_project_path(path: &str) -> Option<String> {
    let p = Path::new(path);
    if p.exists() {
        let mut current = p.parent();
        while let Some(dir) = current {
            if dir.join(".git").is_dir() {
                return Some(dir.to_string_lossy().to_string());
            }
            current = dir.parent();
        }
    }
    p.parent().map(|parent| parent.to_string_lossy().to_string())
}

// ------------------------------------------------------------------
// Activity Logger
// ------------------------------------------------------------------

pub struct ActivityLogger {
    log_path: PathBuf,
    session_id: String,
    last_activity_ts: u64,
    session_timeout_secs: u64,
    retention_days: u64,
    privacy: PrivacyConfig,
    known_projects: HashSet<String>,
    new_projects: Vec<String>,
}

impl ActivityLogger {
    pub fn new() -> Result<Self, ScribeError> {
        let log_dir = scribe_dir();
        std::fs::create_dir_all(&log_dir)?;
        let log_path = log_dir.join("activity.log");

        let retention_days = std::env::var("AURA_SCRIBE_RETENTION_DAYS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(30);

        let mut logger = Self {
            log_path,
            session_id: generate_session_id(),
            last_activity_ts: now_secs(),
            session_timeout_secs: 30 * 60,
            retention_days,
            privacy: PrivacyConfig::from_env(),
            known_projects: HashSet::new(),
            new_projects: Vec::new(),
        };

        if logger.privacy.enabled {
            logger.load_known_projects()?;
            logger.purge_old_entries()?;
        }

        Ok(logger)
    }

    pub fn privacy(&self) -> &PrivacyConfig {
        &self.privacy
    }

    /// Log an event. Returns `Ok(Some(new_session_id))` when a new session
    /// is started because the inactivity timeout elapsed.
    pub fn log_event(
        &mut self,
        source: &str,
        event_type: &str,
        payload: Value,
    ) -> Result<Option<String>, ScribeError> {
        if self.privacy.should_exclude(source, &payload) {
            return Ok(None);
        }

        if let Some(path) = payload.get("path").and_then(|v| v.as_str()) {
            if let Some(project) = detect_project(path) {
                if self.known_projects.insert(project.clone()) {
                    self.new_projects.push(project);
                }
            }
        }

        let new_session = self.maybe_rotate_session();
        let session_id = self.session_id.clone();

        let entry = ActivityEntry {
            timestamp: now_secs(),
            session_id,
            event_type: event_type.to_string(),
            source: source.to_string(),
            payload,
        };

        self.append_entry(&entry)?;
        Ok(new_session)
    }

    fn maybe_rotate_session(&mut self) -> Option<String> {
        let now = now_secs();
        if now.saturating_sub(self.last_activity_ts) > self.session_timeout_secs {
            self.session_id = generate_session_id();
            self.last_activity_ts = now;
            Some(self.session_id.clone())
        } else {
            self.last_activity_ts = now;
            None
        }
    }

    fn append_entry(&self, entry: &ActivityEntry) -> Result<(), ScribeError> {
        let json = serde_json::to_string(entry)?;
        let line = if self.privacy.encrypt {
            if let Some(ref pwd) = self.privacy.password {
                encrypt(json.as_bytes(), pwd)?
            } else {
                json
            }
        } else {
            json
        };

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        writeln!(file, "{}", line)?;
        Ok(())
    }

    pub fn read_entries(&self) -> Result<Vec<ActivityEntry>, ScribeError> {
        if !self.log_path.exists() {
            return Ok(Vec::new());
        }

        let file = File::open(&self.log_path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();

        for line_result in reader.lines() {
            let line = line_result?;
            if line.trim().is_empty() {
                continue;
            }

            let decrypted = if self.privacy.encrypt {
                if let Some(ref pwd) = self.privacy.password {
                    match decrypt(&line, pwd) {
                        Ok(plain) => String::from_utf8_lossy(&plain).to_string(),
                        Err(_) => continue,
                    }
                } else {
                    line
                }
            } else {
                line
            };

            if let Ok(entry) = serde_json::from_str::<ActivityEntry>(&decrypted) {
                entries.push(entry);
            }
        }

        Ok(entries)
    }

    pub fn purge_old_entries(&self) -> Result<(), ScribeError> {
        if !self.log_path.exists() {
            return Ok(());
        }

        let cutoff = now_secs().saturating_sub(self.retention_days * 24 * 60 * 60);
        let kept: Vec<ActivityEntry> = self
            .read_entries()?
            .into_iter()
            .filter(|e| e.timestamp >= cutoff)
            .collect();

        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&self.log_path)?;

        for entry in kept {
            let json = serde_json::to_string(&entry)?;
            let line = if self.privacy.encrypt {
                if let Some(ref pwd) = self.privacy.password {
                    encrypt(json.as_bytes(), pwd)?
                } else {
                    json
                }
            } else {
                json
            };
            writeln!(file, "{}", line)?;
        }

        Ok(())
    }

    pub fn take_new_projects(&mut self) -> Vec<String> {
        std::mem::take(&mut self.new_projects)
    }

    fn load_known_projects(&mut self) -> Result<(), ScribeError> {
        let entries = self.read_entries()?;
        for entry in &entries {
            if let Some(path) = entry.payload.get("path").and_then(|v| v.as_str()) {
                if let Some(project) = detect_project(path) {
                    self.known_projects.insert(project);
                }
            }
        }
        Ok(())
    }
}

// ------------------------------------------------------------------
// Summarizer
// ------------------------------------------------------------------

struct ProjectAccumulator {
    name: String,
    path: Option<String>,
    time_spent_secs: u64,
    files_touched: HashSet<String>,
    commands_run: HashSet<String>,
}

impl ProjectAccumulator {
    fn into_summary(self) -> ProjectSummary {
        let mut files: Vec<String> = self.files_touched.into_iter().collect();
        files.sort();
        let mut commands: Vec<String> = self.commands_run.into_iter().collect();
        commands.sort();
        ProjectSummary {
            name: self.name,
            path: self.path,
            time_spent_secs: self.time_spent_secs,
            files_touched: files,
            commands_run: commands,
        }
    }
}

pub struct Summarizer;

impl Summarizer {
    pub fn query_range(entries: &[ActivityEntry], start: u64, end: u64) -> Vec<ActivityEntry> {
        entries
            .iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .cloned()
            .collect()
    }

    pub fn search(entries: &[ActivityEntry], terms: &[String], days: u32) -> Vec<ActivityEntry> {
        let cutoff = now_secs().saturating_sub((days as u64) * 86400);
        let terms_lower: Vec<String> = terms.iter().map(|t| t.to_lowercase()).collect();

        entries
            .iter()
            .filter(|e| {
                if e.timestamp < cutoff {
                    return false;
                }
                let haystack = format!("{} {}", e.source, e.payload).to_lowercase();
                terms_lower.iter().all(|term| haystack.contains(term))
            })
            .cloned()
            .collect()
    }

    pub fn summarize_day(entries: &[ActivityEntry], date_str: &str) -> DaySummary {
        let (start, end) = match day_bounds(date_str) {
            Some(b) => b,
            None => {
                return DaySummary {
                    date: date_str.to_string(),
                    projects: Vec::new(),
                    total_active_hours: 0.0,
                    apps_used: Vec::new(),
                    key_files: Vec::new(),
                };
            }
        };
        let day_entries = Self::query_range(entries, start, end);
        Self::summarize_from_entries(&day_entries, date_str)
    }

    fn summarize_from_entries(entries: &[ActivityEntry], label: &str) -> DaySummary {
        let mut app_times: HashMap<String, u64> = HashMap::new();
        let mut project_acc: HashMap<String, ProjectAccumulator> = HashMap::new();
        let mut key_files: HashSet<String> = HashSet::new();
        let mut all_commands: Vec<(u64, String)> = Vec::new();

        for i in 0..entries.len() {
            let entry = &entries[i];
            let duration = if i + 1 < entries.len() {
                (entries[i + 1].timestamp - entry.timestamp).min(300)
            } else {
                0
            };

            let app_name = entry
                .payload
                .get("app")
                .and_then(|v| v.as_str())
                .or_else(|| entry.payload.get("window_title").and_then(|v| v.as_str()))
                .unwrap_or(&entry.source);
            *app_times.entry(app_name.to_string()).or_insert(0) += duration;

            if let Some(path) = entry.payload.get("path").and_then(|v| v.as_str()) {
                key_files.insert(path.to_string());
                if let Some(proj_name) = detect_project(path) {
                    let acc = project_acc
                        .entry(proj_name.clone())
                        .or_insert_with(|| ProjectAccumulator {
                            name: proj_name.clone(),
                            path: detect_project_path(path),
                            time_spent_secs: 0,
                            files_touched: HashSet::new(),
                            commands_run: HashSet::new(),
                        });
                    acc.time_spent_secs += duration;
                    acc.files_touched.insert(path.to_string());
                }
            }

            if entry.event_type == "command" || entry.source == "shell" {
                if let Some(cmd) = entry.payload.get("command").and_then(|v| v.as_str()) {
                    all_commands.push((entry.timestamp, cmd.to_string()));
                }
            }
        }

        // Attribute commands to the nearest preceding project event (within 10 min).
        for (ts, cmd) in &all_commands {
            let mut nearest: Option<(u64, String)> = None;
            for entry in entries.iter().rev() {
                if entry.timestamp > *ts {
                    continue;
                }
                if ts - entry.timestamp > 600 {
                    break;
                }
                if let Some(path) = entry.payload.get("path").and_then(|v| v.as_str()) {
                    if let Some(proj) = detect_project(path) {
                        nearest = Some((entry.timestamp, proj));
                        break;
                    }
                }
            }

            if let Some((_, proj)) = nearest {
                if let Some(acc) = project_acc.get_mut(&proj) {
                    acc.commands_run.insert(cmd.clone());
                }
            } else {
                let uncategorized = "uncategorized".to_string();
                let acc = project_acc.entry(uncategorized.clone()).or_insert_with(|| {
                    ProjectAccumulator {
                        name: uncategorized,
                        path: None,
                        time_spent_secs: 0,
                        files_touched: HashSet::new(),
                        commands_run: HashSet::new(),
                    }
                });
                acc.commands_run.insert(cmd.clone());
            }
        }

        let total_active_secs: u64 = app_times.values().sum();
        let mut apps_used: Vec<(String, u64)> = app_times.into_iter().collect();
        apps_used.sort_by(|a, b| b.1.cmp(&a.1));

        let mut key_files: Vec<String> = key_files.into_iter().collect();
        key_files.sort();

        let mut projects: Vec<ProjectSummary> =
            project_acc.into_values().map(|a| a.into_summary()).collect();
        projects.sort_by(|a, b| b.time_spent_secs.cmp(&a.time_spent_secs));

        DaySummary {
            date: label.to_string(),
            projects,
            total_active_hours: total_active_secs as f32 / 3600.0,
            apps_used,
            key_files,
        }
    }

    pub fn list_projects(entries: &[ActivityEntry]) -> Vec<ProjectSummary> {
        let mut acc: HashMap<String, ProjectAccumulator> = HashMap::new();

        for i in 0..entries.len() {
            let entry = &entries[i];
            let duration = if i + 1 < entries.len() {
                (entries[i + 1].timestamp - entry.timestamp).min(300)
            } else {
                0
            };

            if let Some(path) = entry.payload.get("path").and_then(|v| v.as_str()) {
                if let Some(proj_name) = detect_project(path) {
                    let a = acc.entry(proj_name.clone()).or_insert_with(|| {
                        ProjectAccumulator {
                            name: proj_name,
                            path: detect_project_path(path),
                            time_spent_secs: 0,
                            files_touched: HashSet::new(),
                            commands_run: HashSet::new(),
                        }
                    });
                    a.time_spent_secs += duration;
                    a.files_touched.insert(path.to_string());
                }
            }

            if entry.event_type == "command" || entry.source == "shell" {
                if let Some(cmd) = entry.payload.get("command").and_then(|v| v.as_str()) {
                    let mut best: Option<(u64, String)> = None;
                    for j in (0..i).rev() {
                        let prev = &entries[j];
                        if prev.timestamp + 600 < entry.timestamp {
                            break;
                        }
                        if let Some(path) = prev.payload.get("path").and_then(|v| v.as_str()) {
                            if let Some(proj) = detect_project(path) {
                                best = Some((prev.timestamp, proj));
                                break;
                            }
                        }
                    }
                    if let Some((_, proj)) = best {
                        if let Some(a) = acc.get_mut(&proj) {
                            a.commands_run.insert(cmd.to_string());
                        }
                    }
                }
            }
        }

        let mut projects: Vec<ProjectSummary> = acc.into_values().map(|a| a.into_summary()).collect();
        projects.sort_by(|a, b| b.time_spent_secs.cmp(&a.time_spent_secs));
        projects
    }

    pub fn natural_query(entries: &[ActivityEntry], query: &str) -> Value {
        let q = query.to_lowercase();

        if q.contains("yesterday") {
            let date = today_naive().pred_opt().unwrap_or_else(|| today_naive());
            let mut day_entries = filter_entries_by_date(entries, &date);
            apply_time_filter(&mut day_entries, &q);
            return serde_json::to_value(Self::summarize_from_entries(
                &day_entries,
                &date.format("%Y-%m-%d").to_string(),
            ))
            .unwrap_or_default();
        }

        if q.contains("today") {
            let date = today_naive();
            let mut day_entries = filter_entries_by_date(entries, &date);
            apply_time_filter(&mut day_entries, &q);
            return serde_json::to_value(Self::summarize_from_entries(
                &day_entries,
                &date.format("%Y-%m-%d").to_string(),
            ))
            .unwrap_or_default();
        }

        if q.contains("week") {
            return Self::week_summary(entries);
        }

        let weekdays = [
            ("monday", Weekday::Mon),
            ("tuesday", Weekday::Tue),
            ("wednesday", Weekday::Wed),
            ("thursday", Weekday::Thu),
            ("friday", Weekday::Fri),
            ("saturday", Weekday::Sat),
            ("sunday", Weekday::Sun),
        ];

        for (name, wd) in &weekdays {
            if q.contains(name) {
                if let Some(date) = find_recent_weekday(*wd) {
                    let mut day_entries = filter_entries_by_date(entries, &date);
                    apply_time_filter(&mut day_entries, &q);
                    return serde_json::to_value(Self::summarize_from_entries(
                        &day_entries,
                        &date.format("%Y-%m-%d").to_string(),
                    ))
                    .unwrap_or_default();
                }
            }
        }

        if q.contains("command") || q.contains("find") || q.contains("search") {
            let ignore: HashSet<&str> = [
                "find", "that", "command", "i", "used", "for", "the", "my", "a", "an", "what",
                "did", "run", "search", "look", "use", "to", "in", "on", "with",
            ]
            .into_iter()
            .collect();
            let terms: Vec<String> = q
                .split_whitespace()
                .filter(|w| !ignore.contains(w))
                .map(|s| s.to_string())
                .collect();
            let results = Self::search(entries, &terms, 30);
            let commands: Vec<String> = results
                .iter()
                .filter(|e| e.event_type == "command" || e.source == "shell")
                .filter_map(|e| {
                    e.payload.get("command").and_then(|v| v.as_str()).map(|s| s.to_string())
                })
                .collect();
            return serde_json::json!({ "commands": commands });
        }

        // Default: today
        let date = today_naive();
        let day_entries = filter_entries_by_date(entries, &date);
        serde_json::to_value(Self::summarize_from_entries(
            &day_entries,
            &date.format("%Y-%m-%d").to_string(),
        ))
        .unwrap_or_default()
    }

    fn week_summary(entries: &[ActivityEntry]) -> Value {
        let mut summaries = Vec::new();
        let mut date = today_naive();
        for _ in 0..7 {
            let day_entries = filter_entries_by_date(entries, &date);
            summaries.push(Self::summarize_from_entries(
                &day_entries,
                &date.format("%Y-%m-%d").to_string(),
            ));
            date = match date.pred_opt() {
                Some(d) => d,
                None => break,
            };
        }
        summaries.reverse();
        serde_json::to_value(summaries).unwrap_or_default()
    }
}

// ------------------------------------------------------------------
// Date / time helpers
// ------------------------------------------------------------------

fn today_naive() -> NaiveDate {
    Local::now().date_naive()
}

fn find_recent_weekday(target: Weekday) -> Option<NaiveDate> {
    let mut date = today_naive();
    for _ in 0..7 {
        if date.weekday() == target {
            return Some(date);
        }
        date = date.pred_opt()?;
    }
    None
}

fn day_bounds(date_str: &str) -> Option<(u64, u64)> {
    let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok()?;
    let start = date
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(Local)
        .earliest()?
        .timestamp() as u64;
    let end = date
        .and_hms_opt(23, 59, 59)?
        .and_local_timezone(Local)
        .earliest()?
        .timestamp() as u64;
    Some((start, end))
}

fn filter_entries_by_date(entries: &[ActivityEntry], date: &NaiveDate) -> Vec<ActivityEntry> {
    let date_str = date.format("%Y-%m-%d").to_string();
    let (start, end) = match day_bounds(&date_str) {
        Some(b) => b,
        None => return Vec::new(),
    };
    Summarizer::query_range(entries, start, end)
}

fn apply_time_filter(entries: &mut Vec<ActivityEntry>, q: &str) {
    if q.contains("morning") {
        entries.retain(|e| {
            DateTime::from_timestamp(e.timestamp as i64, 0)
                .map(|dt| dt.with_timezone(&Local).hour() >= 6 && dt.with_timezone(&Local).hour() < 12)
                .unwrap_or(false)
        });
    } else if q.contains("afternoon") {
        entries.retain(|e| {
            DateTime::from_timestamp(e.timestamp as i64, 0)
                .map(|dt| dt.with_timezone(&Local).hour() >= 12 && dt.with_timezone(&Local).hour() < 18)
                .unwrap_or(false)
        });
    } else if q.contains("evening") {
        entries.retain(|e| {
            DateTime::from_timestamp(e.timestamp as i64, 0)
                .map(|dt| dt.with_timezone(&Local).hour() >= 18 && dt.with_timezone(&Local).hour() < 22)
                .unwrap_or(false)
        });
    } else if q.contains("night") {
        entries.retain(|e| {
            DateTime::from_timestamp(e.timestamp as i64, 0)
                .map(|dt| {
                    let h = dt.with_timezone(&Local).hour();
                    h >= 22 || h < 6
                })
                .unwrap_or(false)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aes_roundtrip() {
        let plain = b"hello world";
        let password = "test-password";
        let encrypted = encrypt(plain, password).unwrap();
        let decrypted = decrypt(&encrypted, password).unwrap();
        assert_eq!(decrypted, plain);
    }
}
