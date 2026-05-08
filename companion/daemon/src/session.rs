//! Companion session — tracks per-user conversation state

use std::time::{SystemTime, UNIX_EPOCH};

/// A companion session for one user
#[derive(Debug)]
#[allow(dead_code)]
pub struct CompanionSession {
    pub user_id: String,
    pub started_at: u64,
    pub turn_count: u32,
    pub last_active: u64,
}

#[allow(dead_code)]
impl CompanionSession {
    pub fn new(user_id: impl Into<String>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            user_id: user_id.into(),
            started_at: now,
            turn_count: 0,
            last_active: now,
        }
    }

    pub fn tick(&mut self) {
        self.turn_count += 1;
        self.last_active = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
    }

    pub fn idle_secs(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        now.saturating_sub(self.last_active)
    }
}
