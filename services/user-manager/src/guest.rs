//! Guest mode — temporary sessions that leave no trace
//!
//! When an unknown person sits down:
//! - They get a fresh, isolated session
//! - Nothing is stored after they leave
//! - They can't see any personal data
//! - If they want, they can enroll to become a real user

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct GuestSession {
    pub session_id: String,
    pub started_at: u64,
    pub expires_at: u64,
    pub restrictions: GuestRestrictions,
}

#[derive(Debug, Clone)]
pub struct GuestRestrictions {
    /// Can access the internet
    pub internet: bool,
    /// Can use the AI companion
    pub companion: bool,
    /// Can access local files
    pub local_files: bool,
    /// Can install apps
    pub install_apps: bool,
    /// Can access camera/mic
    pub camera_mic: bool,
    /// Duration limit in minutes (None = unlimited)
    pub duration_minutes: Option<u32>,
}

impl Default for GuestRestrictions {
    fn default() -> Self {
        Self {
            internet: true,
            companion: true,
            local_files: false,
            install_apps: false,
            camera_mic: false,
            duration_minutes: Some(60),
        }
    }
}

impl GuestSession {
    pub fn new() -> Self {
        let now = now_secs();
        let restrictions = GuestRestrictions::default();
        let expires_at = restrictions.duration_minutes
            .map(|m| now + (m as u64 * 60))
            .unwrap_or(u64::MAX);

        Self {
            session_id: format!("guest-{}", now),
            started_at: now,
            expires_at,
            restrictions,
        }
    }

    pub fn is_expired(&self) -> bool {
        now_secs() >= self.expires_at
    }

    pub fn minutes_remaining(&self) -> Option<u32> {
        if self.expires_at == u64::MAX {
            None
        } else {
            let remaining = self.expires_at.saturating_sub(now_secs());
            Some((remaining / 60) as u32)
        }
    }

    /// What the guest sees on their home screen
    pub fn welcome_message(&self) -> String {
        format!(
            "Welcome! You're using AuraOS as a guest. Your session is private and won't be saved.{}",
            if let Some(mins) = self.minutes_remaining() {
                format!(" Session ends in {} minutes.", mins)
            } else {
                String::new()
            }
        )
    }
}

impl Default for GuestSession {
    fn default() -> Self { Self::new() }
}

/// Policy for how guest sessions are offered
#[derive(Debug, Clone)]
pub struct GuestPolicy {
    /// Whether guest mode is enabled at all
    pub enabled: bool,
    /// Whether to offer enrollment at the end of a guest session
    pub offer_enrollment: bool,
    /// Maximum concurrent guest sessions
    pub max_concurrent: u8,
    /// Default restrictions for new guests
    pub default_restrictions: GuestRestrictions,
}

impl Default for GuestPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            offer_enrollment: true,
            max_concurrent: 1,
            default_restrictions: GuestRestrictions::default(),
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
