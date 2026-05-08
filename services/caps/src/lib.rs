//! AuraOS Capability-Based Security — core library
//!
//! Inspired by seL4/Genode: fine-grained, path-scoped, time-bounded capabilities.

use aura_bus::protocol::topic_matches;
use ed25519_dalek::{Signer, Verifier};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// --------------------------------------------------------------------------
/// Errors
/// --------------------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum CapsError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Crypto error: {0}")]
    Crypto(String),
    #[error("Hex decode error: {0}")]
    Hex(#[from] hex::FromHexError),
}

/// --------------------------------------------------------------------------
/// Capability Model
/// --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    FsRead { path: String },
    FsWrite { path: String },
    FsExec { path: String },
    Camera { duration_mins: Option<u32> },
    Microphone { duration_mins: Option<u32> },
    Display,
    Network { domains: Vec<String> },
    NetworkBind { port: Option<u16> },
    BusPublish { topics: Vec<String> },
    BusSubscribe { topics: Vec<String> },
    ProcessSpawn,
    ProcessKill,
    SettingsRead { domain: String },
    SettingsWrite { domain: String },
    ClipboardRead,
    ClipboardWrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub id: String,
    pub service: String,
    pub capability: Capability,
    pub granted_at: u64,
    pub expires_at: Option<u64>,
    pub granted_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

impl CapabilityToken {
    pub fn is_expired(&self, now: u64) -> bool {
        self.expires_at.map(|e| now > e).unwrap_or(false)
    }
}

/// --------------------------------------------------------------------------
/// Helpers
/// --------------------------------------------------------------------------

static TOKEN_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn make_token_id(service: &str, cap: &Capability) -> String {
    let n = TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{}-{}-{}-{}", service, cap_type(cap), now_secs(), n)
}

fn cap_type(cap: &Capability) -> &'static str {
    match cap {
        Capability::FsRead { .. } => "fs_read",
        Capability::FsWrite { .. } => "fs_write",
        Capability::FsExec { .. } => "fs_exec",
        Capability::Camera { .. } => "camera",
        Capability::Microphone { .. } => "microphone",
        Capability::Display => "display",
        Capability::Network { .. } => "network",
        Capability::NetworkBind { .. } => "network_bind",
        Capability::BusPublish { .. } => "bus_publish",
        Capability::BusSubscribe { .. } => "bus_subscribe",
        Capability::ProcessSpawn => "process_spawn",
        Capability::ProcessKill => "process_kill",
        Capability::SettingsRead { .. } => "settings_read",
        Capability::SettingsWrite { .. } => "settings_write",
        Capability::ClipboardRead => "clipboard_read",
        Capability::ClipboardWrite => "clipboard_write",
    }
}

pub fn cap_desc(cap: &Capability) -> String {
    match cap {
        Capability::FsRead { path } => format!("fs_read:{path}"),
        Capability::FsWrite { path } => format!("fs_write:{path}"),
        Capability::FsExec { path } => format!("fs_exec:{path}"),
        Capability::Camera { duration_mins } => format!("camera:{duration_mins:?}"),
        Capability::Microphone { duration_mins } => format!("microphone:{duration_mins:?}"),
        Capability::Display => "display".to_string(),
        Capability::Network { domains } => format!("network:{domains:?}"),
        Capability::NetworkBind { port } => format!("network_bind:{port:?}"),
        Capability::BusPublish { topics } => format!("bus_publish:{topics:?}"),
        Capability::BusSubscribe { topics } => format!("bus_subscribe:{topics:?}"),
        Capability::ProcessSpawn => "process_spawn".to_string(),
        Capability::ProcessKill => "process_kill".to_string(),
        Capability::SettingsRead { domain } => format!("settings_read:{domain}"),
        Capability::SettingsWrite { domain } => format!("settings_write:{domain}"),
        Capability::ClipboardRead => "clipboard_read".to_string(),
        Capability::ClipboardWrite => "clipboard_write".to_string(),
    }
}

/// --------------------------------------------------------------------------
/// Token Signing
/// --------------------------------------------------------------------------

pub struct TokenSigner {
    keypair: ed25519_dalek::SigningKey,
}

impl TokenSigner {
    pub fn load_or_generate(path: &Path) -> Result<Self, CapsError> {
        if path.exists() {
            let hex_key = std::fs::read_to_string(path)?;
            let bytes = hex::decode(hex_key.trim())?;
            let seed: [u8; 32] = bytes
                .try_into()
                .map_err(|_| CapsError::Crypto("Invalid key length".to_string()))?;
            let keypair = ed25519_dalek::SigningKey::from_bytes(&seed);
            Ok(Self { keypair })
        } else {
            let mut seed = [0u8; 32];
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut seed);
            let keypair = ed25519_dalek::SigningKey::from_bytes(&seed);
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let hex_key = hex::encode(keypair.to_bytes());
            std::fs::write(path, hex_key)?;
            Ok(Self { keypair })
        }
    }

    pub fn sign(&self, token: &CapabilityToken) -> String {
        let mut token_to_sign = token.clone();
        token_to_sign.signature = None;
        let canonical =
            serde_json::to_string(&token_to_sign).expect("JSON serialization should not fail");
        let signature = self.keypair.sign(canonical.as_bytes());
        hex::encode(signature.to_bytes())
    }

    pub fn verify(&self, token: &CapabilityToken, signature: &str) -> bool {
        let mut token_to_verify = token.clone();
        token_to_verify.signature = None;
        let canonical = match serde_json::to_string(&token_to_verify) {
            Ok(s) => s,
            Err(_) => return false,
        };
        let sig_bytes = match hex::decode(signature) {
            Ok(b) => b,
            Err(_) => return false,
        };
        let sig_array: [u8; 64] = match sig_bytes.try_into() {
            Ok(a) => a,
            Err(_) => return false,
        };
        let sig = ed25519_dalek::Signature::from_bytes(&sig_array);
        self.keypair
            .verifying_key()
            .verify(canonical.as_bytes(), &sig)
            .is_ok()
    }
}

fn runtime_signing_key_path() -> PathBuf {
    PathBuf::from("/run/auraos/secrets/caps.key")
}

fn fallback_signing_key_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config/auraos/caps/signing.key")
}

fn signing_key_path() -> PathBuf {
    let runtime = runtime_signing_key_path();
    if runtime.exists() {
        runtime
    } else {
        fallback_signing_key_path()
    }
}

/// --------------------------------------------------------------------------
/// Path / Pattern Matching
/// --------------------------------------------------------------------------

pub fn path_matches(pattern: &str, path: &str) -> bool {
    let pat = pattern.trim_end_matches('/');
    let pth = path.trim_end_matches('/');
    if pat == "**" || pat == "*" {
        return true;
    }
    let pat_parts: Vec<&str> = pat.split('/').collect();
    let path_parts: Vec<&str> = pth.split('/').collect();
    let mut pi = 0;
    let mut pj = 0;
    while pi < pat_parts.len() && pj < path_parts.len() {
        match pat_parts[pi] {
            "**" => return true,
            "*" => {
                pi += 1;
                pj += 1;
            }
            seg if seg == path_parts[pj] => {
                pi += 1;
                pj += 1;
            }
            _ => return false,
        }
    }
    pi == pat_parts.len() && pj == path_parts.len()
}

/// --------------------------------------------------------------------------
/// Capability Matching
/// --------------------------------------------------------------------------

pub fn cap_matches(granted: &Capability, requested: &Capability) -> bool {
    use Capability::*;
    match (granted, requested) {
        (FsRead { path: gp }, FsRead { path: rp }) => path_matches(gp, rp),
        (FsWrite { path: gp }, FsWrite { path: rp }) => path_matches(gp, rp),
        (FsExec { path: gp }, FsExec { path: rp }) => path_matches(gp, rp),
        (Camera { duration_mins: gd }, Camera { duration_mins: rd }) => match (gd, rd) {
            (None, _) => true,
            (Some(g), Some(r)) => r <= g,
            (Some(_), None) => false,
        },
        (Microphone { duration_mins: gd }, Microphone { duration_mins: rd }) => match (gd, rd) {
            (None, _) => true,
            (Some(g), Some(r)) => r <= g,
            (Some(_), None) => false,
        },
        (Display, Display) => true,
        (Network { domains: gd }, Network { domains: rd }) => {
            if gd.is_empty() || gd.contains(&"*".to_string()) {
                true
            } else {
                rd.iter().all(|d| gd.contains(d))
            }
        }
        (NetworkBind { port: gp }, NetworkBind { port: rp }) => match (gp, rp) {
            (None, _) => true,
            (Some(g), Some(r)) => g == r,
            (Some(_), None) => false,
        },
        (BusPublish { topics: gt }, BusPublish { topics: rt }) => {
            if gt.is_empty() || gt.contains(&"*".to_string()) {
                true
            } else {
                rt.iter().all(|t| gt.iter().any(|g| topic_matches(g, t)))
            }
        }
        (BusSubscribe { topics: gt }, BusSubscribe { topics: rt }) => {
            if gt.is_empty() || gt.contains(&"*".to_string()) {
                true
            } else {
                rt.iter().all(|t| gt.iter().any(|g| topic_matches(g, t)))
            }
        }
        (ProcessSpawn, ProcessSpawn) => true,
        (ProcessKill, ProcessKill) => true,
        (SettingsRead { domain: gd }, SettingsRead { domain: rd }) => gd == rd,
        (SettingsWrite { domain: gd }, SettingsWrite { domain: rd }) => gd == rd,
        (ClipboardRead, ClipboardRead) => true,
        (ClipboardWrite, ClipboardWrite) => true,
        _ => false,
    }
}

/// --------------------------------------------------------------------------
/// Capability Registry
/// --------------------------------------------------------------------------

pub struct CapabilityRegistry {
    grants: HashMap<String, Vec<CapabilityToken>>,
    signer: Option<TokenSigner>,
    strict: bool,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        let signer = TokenSigner::load_or_generate(&signing_key_path()).ok();
        let mut reg = Self {
            grants: HashMap::new(),
            signer,
            strict: false,
        };
        reg.load_defaults();
        reg
    }

    pub fn set_strict(&mut self, strict: bool) {
        self.strict = strict;
    }

    pub fn grants_for(&self, service: &str) -> &[CapabilityToken] {
        self.grants.get(service).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn add_grant(&mut self, mut token: CapabilityToken) {
        if let Some(ref signer) = self.signer {
            let sig = signer.sign(&token);
            token.signature = Some(sig);
        }
        self.grants
            .entry(token.service.clone())
            .or_default()
            .push(token);
    }

    pub fn revoke_by_id(&mut self, service: &str, token_id: &str) -> bool {
        if let Some(list) = self.grants.get_mut(service) {
            let before = list.len();
            list.retain(|t| t.id != token_id);
            return list.len() < before;
        }
        false
    }

    pub fn revoke_capability(&mut self, service: &str, cap: &Capability) -> bool {
        if let Some(list) = self.grants.get_mut(service) {
            let before = list.len();
            list.retain(|t| !cap_matches(&t.capability, cap));
            return list.len() < before;
        }
        false
    }

    pub fn has_capability(&self, service: &str, cap: &Capability) -> bool {
        let now = now_secs();
        self.grants_for(service)
            .iter()
            .any(|t| {
                if t.is_expired(now) {
                    return false;
                }
                if let Some(ref sig) = t.signature {
                    if let Some(ref signer) = self.signer {
                        if !signer.verify(t, sig) {
                            return false;
                        }
                    }
                } else if self.strict {
                    return false;
                }
                cap_matches(&t.capability, cap)
            })
    }

    pub fn cleanup_expired(&mut self, now: u64) -> Vec<(String, CapabilityToken)> {
        let mut expired = Vec::new();
        for (service, list) in self.grants.iter_mut() {
            let mut i = 0;
            while i < list.len() {
                if list[i].is_expired(now) {
                    expired.push((service.clone(), list.remove(i)));
                } else {
                    i += 1;
                }
            }
        }
        expired
    }

    pub fn total_grants(&self) -> usize {
        self.grants.values().map(|v| v.len()).sum()
    }

    // -----------------------------------------------------------------------
    // Default loading
    // -----------------------------------------------------------------------

    fn load_defaults(&mut self) {
        let path = default_caps_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut defaults = Self::builtin_defaults();
            if let Some(ref signer) = self.signer {
                for tokens in defaults.values_mut() {
                    for token in tokens {
                        let sig = signer.sign(token);
                        token.signature = Some(sig);
                    }
                }
            }
            if let Ok(json) = serde_json::to_string_pretty(&defaults) {
                let _ = std::fs::write(&path, json);
            }
            for (service, tokens) in defaults {
                self.grants.insert(service, tokens);
            }
        } else {
            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    match serde_json::from_str::<HashMap<String, Vec<CapabilityToken>>>(&content) {
                        Ok(map) => {
                            for (service, tokens) in map {
                                self.grants.insert(service, tokens);
                            }
                        }
                        Err(e) => {
                            log::warn!("[caps] Failed to parse default caps: {e}");
                        }
                    }
                }
                Err(e) => {
                    log::warn!("[caps] Failed to read default caps: {e}");
                }
            }
        }
    }

    fn builtin_defaults() -> HashMap<String, Vec<CapabilityToken>> {
        let now = now_secs();
        let mut map = HashMap::new();

        let mut add = |service: &str, cap: Capability| {
            let token = CapabilityToken {
                id: make_token_id(service, &cap),
                service: service.to_string(),
                capability: cap,
                granted_at: now,
                expires_at: None,
                granted_by: "system".to_string(),
                signature: None,
            };
            map.entry(service.to_string())
                .or_insert_with(Vec::new)
                .push(token);
        };

        add("aura-bus", Capability::BusPublish { topics: vec!["*".to_string()] });
        add("aura-bus", Capability::BusSubscribe { topics: vec!["*".to_string()] });
        add("aura-display", Capability::Display);
        add("aura-audio", Capability::Microphone { duration_mins: None });
        add("aura-audio", Capability::Network { domains: vec!["*".to_string()] });
        add("aura-camera", Capability::Camera { duration_mins: None });
        add("aura-network", Capability::Network { domains: vec!["*".to_string()] });
        add("aura-network", Capability::NetworkBind { port: None });
        add("aura-files", Capability::FsRead { path: "/home/*".to_string() });
        add("aura-files", Capability::FsWrite { path: "/home/*".to_string() });

        map
    }
}

fn default_caps_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config/auraos/caps/default.json")
}

/// --------------------------------------------------------------------------
/// Permission Enforcer
/// --------------------------------------------------------------------------

pub struct PermissionEnforcer;

#[derive(Debug, Clone)]
pub enum Decision {
    AutoGrant,
    NeedsApproval { reason: String },
    Deny { reason: String },
}

impl PermissionEnforcer {
    pub fn check(service: &str, cap: &Capability, registry: &CapabilityRegistry) -> bool {
        registry.has_capability(service, cap)
    }

    pub fn evaluate_request(service: &str, cap: &Capability) -> Decision {
        use Capability::*;

        // Well-known system services get their expected defaults automatically
        match (service, cap) {
            ("aura-bus", BusPublish { .. }) | ("aura-bus", BusSubscribe { .. }) => {
                return Decision::AutoGrant;
            }
            ("aura-display", Display) => return Decision::AutoGrant,
            ("aura-audio", Microphone { .. }) => return Decision::AutoGrant,
            ("aura-camera", Camera { .. }) => return Decision::AutoGrant,
            ("aura-network", Network { .. }) | ("aura-network", NetworkBind { .. }) => {
                return Decision::AutoGrant;
            }
            ("aura-files", FsRead { path }) if is_safe_path(path) => return Decision::AutoGrant,
            ("aura-files", FsWrite { path }) if is_safe_path(path) => return Decision::AutoGrant,
            _ => {}
        }

        // General sensitivity rules
        match cap {
            FsExec { .. } => Decision::NeedsApproval {
                reason: "Executable permission requires explicit user approval".to_string(),
            },
            FsWrite { path } if !is_safe_path(path) => Decision::NeedsApproval {
                reason: format!("Write access to {path} requires approval"),
            },
            ProcessSpawn | ProcessKill => Decision::NeedsApproval {
                reason: "Process control requires explicit user approval".to_string(),
            },
            Camera { .. } | Microphone { .. } => Decision::NeedsApproval {
                reason: "Media device access requires explicit user approval".to_string(),
            },
            Network { domains } if domains.is_empty() || domains.contains(&"*".to_string()) => {
                Decision::NeedsApproval {
                    reason: "Unrestricted network access requires explicit user approval"
                        .to_string(),
                }
            }
            NetworkBind { .. } => Decision::NeedsApproval {
                reason: "Network binding requires explicit user approval".to_string(),
            },
            SettingsWrite { .. } => Decision::NeedsApproval {
                reason: "Settings modification requires explicit user approval".to_string(),
            },
            ClipboardRead | ClipboardWrite => Decision::NeedsApproval {
                reason: "Clipboard access requires explicit user approval".to_string(),
            },
            BusPublish { topics } | BusSubscribe { topics }
                if topics.is_empty()
                    || topics.contains(&"*".to_string())
                    || topics.iter().any(|t| !is_safe_topic(t)) =>
            {
                Decision::NeedsApproval {
                    reason: "Custom bus topic access requires explicit user approval".to_string(),
                }
            }
            _ => Decision::AutoGrant,
        }
    }
}

fn is_safe_path(path: &str) -> bool {
    use std::path::Path;
    let p = Path::new(path);
    // Reject any path containing parent directory references before canonicalization
    if p.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return false;
    }
    // Try to canonicalize; fall back to cleaning the path if it doesn't exist yet
    let cleaned = p.canonicalize().unwrap_or_else(|_| {
        let mut cleaned = PathBuf::new();
        for comp in p.components() {
            match comp {
                std::path::Component::Normal(s) => cleaned.push(s),
                std::path::Component::RootDir => cleaned.push("/"),
                _ => {}
            }
        }
        cleaned
    });
    cleaned.starts_with("/home") || cleaned.starts_with("/tmp")
}

fn is_safe_topic(topic: &str) -> bool {
    topic.starts_with("presence.")
        || topic.starts_with("session.")
        || topic.starts_with("caps.")
}

/// --------------------------------------------------------------------------
/// Audit Log
/// --------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Grant,
    Use,
    Deny,
    Expire,
    Revoke,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditResult {
    Success,
    Failure,
    Pending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: u64,
    pub action: AuditAction,
    pub service: String,
    pub capability: String,
    pub result: AuditResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub struct AuditLog {
    path: PathBuf,
    buffer: VecDeque<AuditEntry>,
    max_buffer: usize,
}

impl AuditLog {
    pub fn new() -> Self {
        let path = audit_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Self {
            path,
            buffer: VecDeque::with_capacity(1000),
            max_buffer: 1000,
        }
    }

    pub fn log(&mut self, entry: AuditEntry) {
        let line = match serde_json::to_string(&entry) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("[caps] Failed to serialize audit entry: {e}");
                return;
            }
        };
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            use std::io::Write;
            let _ = writeln!(file, "{line}");
        }
        if self.buffer.len() >= self.max_buffer {
            self.buffer.pop_front();
        }
        self.buffer.push_back(entry);
    }

    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        self.buffer.iter().rev().take(limit).cloned().collect()
    }
}

fn audit_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/auraos/caps/audit.log")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_matches_exact() {
        assert!(path_matches("/home/user/docs", "/home/user/docs"));
        assert!(!path_matches("/home/user/docs", "/home/user/pics"));
    }

    #[test]
    fn test_path_matches_wildcard() {
        assert!(path_matches("/home/*", "/home/user"));       // single segment
        assert!(!path_matches("/home/*", "/home/user/docs")); // * = one segment only
        assert!(!path_matches("/home/*", "/tmp/file"));
    }

    #[test]
    fn test_path_matches_globstar() {
        assert!(path_matches("**", "/anything/at/all"));
    }

    #[test]
    fn test_path_traversal_blocked() {
        assert!(!is_safe_path("/home/../etc/shadow"));
        assert!(!is_safe_path("/tmp/../../etc/passwd"));
        assert!(is_safe_path("/home/user/file.txt"));
        assert!(is_safe_path("/tmp/cache/data"));
    }

    #[test]
    fn test_capability_expiration() {
        let token = CapabilityToken {
            id: "test-1".to_string(),
            service: "test".to_string(),
            capability: Capability::Display,
            granted_at: 1000,
            expires_at: Some(2000),
            granted_by: "system".to_string(),
            signature: None,
        };
        assert!(!token.is_expired(1500));
        assert!(token.is_expired(2001));
        assert!(!token.is_expired(2000)); // boundary
    }

    #[test]
    fn test_cap_matches_fs() {
        let granted = Capability::FsRead { path: "/home/*".to_string() };
        let requested = Capability::FsRead { path: "/home/user".to_string() };
        assert!(cap_matches(&granted, &requested));

        let bad = Capability::FsRead { path: "/tmp/file".to_string() };
        assert!(!cap_matches(&granted, &bad));
    }

    #[test]
    fn test_registry_grant_and_check() {
        // Use a service with no builtin defaults to avoid interference
        let svc = "test-svc";
        let mut reg = CapabilityRegistry::new();
        let token = CapabilityToken {
            id: "t1".to_string(),
            service: svc.to_string(),
            capability: Capability::FsRead { path: "/home/*".to_string() },
            granted_at: 1000,
            expires_at: None,
            granted_by: "system".to_string(),
            signature: None,
        };
        reg.add_grant(token);
        assert!(reg.has_capability(svc, &Capability::FsRead { path: "/home/user".to_string() }));
        // FsRead grant should not satisfy FsWrite request (different variant)
        assert!(!reg.has_capability(svc, &Capability::FsWrite { path: "/home/user".to_string() }));
        // But a separate FsWrite grant would
        let write_token = CapabilityToken {
            id: "t2".to_string(),
            service: svc.to_string(),
            capability: Capability::FsWrite { path: "/home/*".to_string() },
            granted_at: 1000,
            expires_at: None,
            granted_by: "system".to_string(),
            signature: None,
        };
        reg.add_grant(write_token);
        assert!(reg.has_capability(svc, &Capability::FsWrite { path: "/home/user".to_string() }));
    }

    #[test]
    fn test_permission_enforcer_auto_grant_safe_paths() {
        let decision = PermissionEnforcer::evaluate_request(
            "aura-files",
            &Capability::FsRead { path: "/home/user/docs".to_string() },
        );
        assert!(matches!(decision, Decision::AutoGrant));
    }

    #[test]
    fn test_permission_enforcer_blocks_traversal() {
        let decision = PermissionEnforcer::evaluate_request(
            "aura-files",
            &Capability::FsWrite { path: "/home/../etc/shadow".to_string() },
        );
        assert!(matches!(decision, Decision::NeedsApproval { .. }));
    }

    #[test]
    fn test_token_sign_and_verify() {
        let signer = TokenSigner::load_or_generate(&std::path::PathBuf::from("/tmp/aura_test_caps.key")).unwrap();
        let token = CapabilityToken {
            id: "sig-test".to_string(),
            service: "test".to_string(),
            capability: Capability::Display,
            granted_at: 1000,
            expires_at: None,
            granted_by: "system".to_string(),
            signature: None,
        };
        let sig = signer.sign(&token);
        assert!(signer.verify(&token, &sig));
        // Tampered signature should fail
        let bad_sig = format!("{}00", &sig[..sig.len().saturating_sub(2)]);
        assert!(!signer.verify(&token, &bad_sig));
    }
}
