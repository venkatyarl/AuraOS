//! Aura Presence — Knows when you're there
//!
//! Fuses camera, microphone, keyboard/mouse, and phone proximity
//! to determine if the user is present, away, or someone else is there.
//!
//! This drives:
//! - Screen wake/sleep
//! - Face unlock
//! - Privacy mode (someone behind you)
//! - Companion behavior (quiet when you're away)
//! - Power management

pub mod detector;
pub mod fusion;

/// Current presence state
#[derive(Debug, Clone)]
pub struct PresenceState {
    pub user: UserPresence,
    pub privacy: PrivacyLevel,
    pub since: u64,
    pub confidence: f32,
    pub sensors_contributing: Vec<PresenceSensor>,
}

impl PresenceState {
    pub fn unknown() -> Self {
        Self {
            user: UserPresence::Unknown,
            privacy: PrivacyLevel::Private,
            since: now_secs(),
            confidence: 0.0,
            sensors_contributing: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserPresence {
    Active,
    Idle,
    BrieflyAway,
    Away,
    Sleeping,
    Unknown,
}

impl UserPresence {
    pub fn is_present(&self) -> bool {
        matches!(self, UserPresence::Active | UserPresence::Idle)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            UserPresence::Active => "active",
            UserPresence::Idle => "idle",
            UserPresence::BrieflyAway => "briefly_away",
            UserPresence::Away => "away",
            UserPresence::Sleeping => "sleeping",
            UserPresence::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyLevel {
    Private,
    Trusted,
    Guarded,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceSensor {
    Camera,
    Microphone,
    Keyboard,
    Mouse,
    PhoneProximity,
    TouchScreen,
}

/// Actions the OS takes based on presence
#[derive(Debug, Clone)]
pub enum PresenceAction {
    WakeScreen,
    DimScreen,
    LockScreen,
    UnlockWithFace,
    EnablePrivacyMode,
    DisablePrivacyMode,
    MuteNotificationSounds,
    UnmuteNotificationSounds,
    PauseMedia,
    ResumeMedia,
    AdjustBrightness(f32),
    CompanionGreeting(String),
}

/// Determine what actions to take given a state transition
pub fn presence_actions(old: &PresenceState, new: &PresenceState) -> Vec<PresenceAction> {
    let mut actions = Vec::new();

    match (old.user, new.user) {
        (prev, UserPresence::Active) if !prev.is_present() => {
            actions.push(PresenceAction::WakeScreen);
            actions.push(PresenceAction::UnlockWithFace);
            actions.push(PresenceAction::ResumeMedia);
        }
        (prev, UserPresence::Away) if prev.is_present() => {
            actions.push(PresenceAction::PauseMedia);
            actions.push(PresenceAction::MuteNotificationSounds);
        }
        (UserPresence::Active, UserPresence::BrieflyAway) => {
            actions.push(PresenceAction::DimScreen);
        }
        _ => {}
    }

    match (old.privacy, new.privacy) {
        (PrivacyLevel::Private, PrivacyLevel::Guarded | PrivacyLevel::Public) => {
            actions.push(PresenceAction::EnablePrivacyMode);
        }
        (PrivacyLevel::Guarded | PrivacyLevel::Public, PrivacyLevel::Private) => {
            actions.push(PresenceAction::DisablePrivacyMode);
        }
        _ => {}
    }

    actions
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
