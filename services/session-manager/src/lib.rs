//! AuraOS Session Manager
//!
//! Manages user sessions with sub-500ms switching.
//! When a user walks away, their session is suspended (surfaces frozen).
//! When they return (or a new user arrives), the session is restored instantly.
//!
//! Session isolation: separate encryption keys, clipboard, network, companion context.

pub mod manager;
pub mod switch;
pub mod storage;

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

// ── Core types ────────────────────────────────────────────────────────────────

/// A user session — everything about their current state
#[derive(Debug)]
pub struct UserSession {
    pub user_id: String,
    pub display_name: String,
    pub state: SessionState,
    pub started_at: u64,
    pub last_active_at: u64,

    /// Encrypted session key (derived from biometric + hardware key)
    pub session_key: [u8; 32],

    /// Active surfaces (frozen when suspended)
    pub surfaces: Vec<FrozenSurface>,

    /// Companion conversation context (serialized)
    pub companion_context: Vec<u8>,

    /// Clipboard contents (encrypted, per-user)
    pub clipboard: Option<ClipboardEntry>,

    /// Active network connections
    pub network_sessions: Vec<NetworkSession>,
}

impl UserSession {
    pub fn new(user_id: impl Into<String>, display_name: impl Into<String>) -> Self {
        let now = now_secs();
        Self {
            user_id: user_id.into(),
            display_name: display_name.into(),
            state: SessionState::Initializing,
            started_at: now,
            last_active_at: now,
            session_key: [0u8; 32], // Phase 4: derive from biometric
            surfaces: Vec::new(),
            companion_context: Vec::new(),
            clipboard: None,
            network_sessions: Vec::new(),
        }
    }

    pub fn touch(&mut self) {
        self.last_active_at = now_secs();
    }

    pub fn idle_secs(&self) -> u64 {
        now_secs().saturating_sub(self.last_active_at)
    }

    pub fn surface_count(&self) -> usize {
        self.surfaces.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    /// Currently displayed — user is active
    Active,
    /// In memory but not displayed — user walked away
    Suspended,
    /// Saved to disk — freed memory for more users
    Hibernated,
    /// Being created (first login or fresh boot)
    Initializing,
    /// Being torn down (logout or shutdown)
    Terminating,
}

/// A surface snapshot for session suspend/restore
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrozenSurface {
    pub surface_id: String,
    pub surface_type: String,
    /// Position: x, y, width, height in logical pixels
    pub position: (f32, f32, f32, f32),
    pub z_order: i32,
    /// Framebuffer thumbnail for instant visual preview on restore
    pub thumbnail: Option<Vec<u8>>,
    /// Full app state for restore
    pub state_blob: Vec<u8>,
}

/// Per-user clipboard with content type
#[derive(Debug, Clone)]
pub struct ClipboardEntry {
    pub content_type: String, // "text/plain", "text/html", "image/png", etc.
    pub data: Vec<u8>,
    pub source_app: String,
    pub copied_at: u64,
}

#[derive(Debug, Clone)]
pub struct NetworkSession {
    pub kind: String, // "http", "websocket", "ssh", "fabric"
    pub remote: String,
    pub encrypted: bool,
    pub session_id: String,
}

/// Session switch animation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchAnimation {
    /// Surfaces dissolve out, new ones materialize in
    Dissolve,
    /// Current session slides away, new slides in
    Slide,
    /// Crossfade between the two
    Crossfade,
    /// Instant (no animation)
    Instant,
}

// ── Session event ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum SessionEvent {
    Created { user_id: String },
    Activated { user_id: String, from_user: Option<String> },
    Suspended { user_id: String, reason: SuspendReason },
    Hibernated { user_id: String },
    Terminated { user_id: String },
    SwitchStarted { from: String, to: String, animation: SwitchAnimation },
    SwitchComplete { from: String, to: String, elapsed_ms: u64 },
}

#[derive(Debug, Clone, Copy)]
pub enum SuspendReason {
    UserSwitched,
    IdleTimeout,
    LowMemory,
    Manual,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
