//! Parental controls — time limits, content filters, supervision
//!
//! No password to bypass. The *parent's face* is the override.
//! Children can ask for more time — the parent gets a notification
//! and approves with a glance at the camera.

use crate::UserId;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ParentalControls {
    /// Whose controls these are
    pub child_id: UserId,
    /// Which adults can approve overrides
    pub supervisors: Vec<UserId>,
    /// Daily time limits per category
    pub time_limits: TimeLimits,
    /// Content restrictions
    pub content: ContentFilter,
    /// App allow/deny list
    pub app_policy: AppPolicy,
    /// Bedtime — no screen after this hour
    pub bedtime: Option<BedtimeConfig>,
    /// Whether parent gets activity reports
    pub activity_reports: bool,
}

#[derive(Debug, Clone)]
pub struct TimeLimits {
    /// Total screen time per day (minutes)
    pub daily_total_minutes: u32,
    /// Entertainment time (games, video) per day
    pub entertainment_minutes: u32,
    /// Minutes used today per category
    pub used_today: HashMap<String, u32>,
}

impl TimeLimits {
    pub fn new(daily_total: u32, entertainment: u32) -> Self {
        Self {
            daily_total_minutes: daily_total,
            entertainment_minutes: entertainment,
            used_today: HashMap::new(),
        }
    }

    pub fn remaining_total(&self) -> u32 {
        let used: u32 = self.used_today.values().sum();
        self.daily_total_minutes.saturating_sub(used)
    }

    pub fn record_usage(&mut self, category: &str, minutes: u32) {
        *self.used_today.entry(category.to_string()).or_insert(0) += minutes;
    }

    pub fn reset_daily(&mut self) {
        self.used_today.clear();
    }
}

#[derive(Debug, Clone)]
pub struct ContentFilter {
    pub block_adult_content: bool,
    pub block_violence: bool,
    pub safe_search: bool,
    pub block_social_media: bool,
    pub allowed_sites: Vec<String>,
    pub blocked_sites: Vec<String>,
}

impl Default for ContentFilter {
    fn default() -> Self {
        Self {
            block_adult_content: true,
            block_violence: false,
            safe_search: true,
            block_social_media: false,
            allowed_sites: Vec::new(),
            blocked_sites: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppPolicy {
    /// Allow all apps by default (deny-list mode)
    pub permissive: bool,
    /// Apps explicitly allowed (in restrictive mode)
    pub allowed: Vec<String>,
    /// Apps explicitly blocked
    pub blocked: Vec<String>,
    /// Require parent approval for new app installs
    pub require_approval_for_install: bool,
}

impl Default for AppPolicy {
    fn default() -> Self {
        Self {
            permissive: true,
            allowed: Vec::new(),
            blocked: Vec::new(),
            require_approval_for_install: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BedtimeConfig {
    /// Hour (24h) after which screen is locked
    pub lock_at_hour: u8,
    /// Hour when screen unlocks in the morning
    pub unlock_at_hour: u8,
    /// Days when bedtime applies (0=Mon, 6=Sun)
    pub days: Vec<u8>,
    /// Minutes of warning before lockout
    pub warning_minutes: u8,
}

impl BedtimeConfig {
    pub fn school_night() -> Self {
        Self {
            lock_at_hour: 21,   // 9 PM
            unlock_at_hour: 7,  // 7 AM
            days: vec![0, 1, 2, 3, 6], // Mon-Thu + Sun
            warning_minutes: 10,
        }
    }

    pub fn weekend() -> Self {
        Self {
            lock_at_hour: 22,   // 10 PM
            unlock_at_hour: 8,  // 8 AM
            days: vec![4, 5],   // Fri-Sat
            warning_minutes: 10,
        }
    }
}

/// Pending request from a child (needs supervisor approval)
#[derive(Debug, Clone)]
pub struct ChildRequest {
    pub child_id: UserId,
    pub kind: RequestKind,
    pub requested_at: u64,
    pub approved: Option<bool>,
    pub approved_by: Option<UserId>,
}

#[derive(Debug, Clone)]
pub enum RequestKind {
    MoreTime { minutes: u32 },
    InstallApp { app_id: String, app_name: String },
    VisitSite { url: String },
    DisableBedtime { reason: String },
}

impl ParentalControls {
    pub fn for_child(child_id: UserId, supervisor: UserId) -> Self {
        Self {
            child_id,
            supervisors: vec![supervisor],
            time_limits: TimeLimits::new(180, 60), // 3 hours total, 1h entertainment
            content: ContentFilter::default(),
            app_policy: AppPolicy::default(),
            bedtime: Some(BedtimeConfig::school_night()),
            activity_reports: true,
        }
    }

    pub fn can_use_app(&self, app_id: &str) -> bool {
        if self.app_policy.blocked.iter().any(|a| a == app_id) {
            return false;
        }
        if self.app_policy.permissive {
            true
        } else {
            self.app_policy.allowed.iter().any(|a| a == app_id)
        }
    }

    pub fn has_time_remaining(&self) -> bool {
        self.time_limits.remaining_total() > 0
    }
}
