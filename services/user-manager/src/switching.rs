//! User switching — fast session handoff when recognition fires
//!
//! Walk up → face detected → session switches in < 500ms.
//! Previous user's session is suspended (not terminated).

use crate::{UserId, AuthMethod, RecognitionAction};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Record of who last used the machine and when
#[derive(Debug, Clone)]
pub struct SwitchEvent {
    pub from_user: Option<UserId>,
    pub to_user: UserId,
    pub method: AuthMethod,
    pub timestamp: u64,
    pub latency_ms: u32,
}

/// State machine for the user-switching flow
pub struct UserSwitcher {
    /// Currently active user (None = nobody / ambient display)
    pub active_user: Option<UserId>,
    /// User-to-last-seen timestamp
    pub last_seen: HashMap<u64, u64>,
    /// Recent switch history
    pub history: Vec<SwitchEvent>,
    /// Max history to keep
    max_history: usize,
}

impl UserSwitcher {
    pub fn new() -> Self {
        Self {
            active_user: None,
            last_seen: HashMap::new(),
            history: Vec::new(),
            max_history: 50,
        }
    }

    /// Called when recognition fires — returns the action to take
    pub fn on_recognition(&self, action: &RecognitionAction) -> SwitchDecision {
        match action {
            RecognitionAction::SwitchToUser { user_id, method } => {
                if self.active_user == Some(*user_id) {
                    SwitchDecision::AlreadyActive
                } else {
                    SwitchDecision::Switch {
                        to: *user_id,
                        method: *method,
                        suspend_current: self.active_user,
                    }
                }
            }
            RecognitionAction::UnknownPerson { offer_guest, .. } => {
                if *offer_guest {
                    SwitchDecision::ShowGuestPrompt
                } else {
                    SwitchDecision::NoAction
                }
            }
            RecognitionAction::ChildDetected { user_id, restrictions } => {
                SwitchDecision::SwitchChild {
                    to: *user_id,
                    suspend_current: self.active_user,
                    restrictions: restrictions.clone(),
                }
            }
            RecognitionAction::NobodyHome => {
                SwitchDecision::ShowAmbientDisplay
            }
            RecognitionAction::MultiplePeople { recognized, .. } => {
                SwitchDecision::AskWhoIsUsing { candidates: recognized.clone() }
            }
        }
    }

    /// Commit a switch — update internal state
    pub fn commit_switch(&mut self, to: UserId, method: AuthMethod) -> SwitchEvent {
        let now = now_secs();
        let event = SwitchEvent {
            from_user: self.active_user,
            to_user: to,
            method,
            timestamp: now,
            latency_ms: 0, // caller fills in after measuring
        };

        self.active_user = Some(to);
        self.last_seen.insert(to.0, now);
        self.history.push(event.clone());

        if self.history.len() > self.max_history {
            self.history.remove(0);
        }

        event
    }

    /// Record that the current user stepped away
    pub fn user_away(&mut self) {
        if let Some(uid) = self.active_user {
            self.last_seen.insert(uid.0, now_secs());
        }
        self.active_user = None;
    }

    /// How long ago (seconds) did a user last use the machine?
    pub fn seconds_since_last_seen(&self, user_id: UserId) -> Option<u64> {
        self.last_seen.get(&user_id.0).map(|&t| now_secs().saturating_sub(t))
    }
}

impl Default for UserSwitcher {
    fn default() -> Self { Self::new() }
}

#[derive(Debug, Clone)]
pub enum SwitchDecision {
    /// Already the active user, do nothing
    AlreadyActive,
    /// Switch to this user, optionally suspending current
    Switch { to: UserId, method: AuthMethod, suspend_current: Option<UserId> },
    /// Switch with child restrictions applied
    SwitchChild { to: UserId, suspend_current: Option<UserId>, restrictions: Vec<String> },
    /// Show the "Who are you?" disambiguation UI
    AskWhoIsUsing { candidates: Vec<UserId> },
    /// Show guest mode offer
    ShowGuestPrompt,
    /// Nobody home — ambient display
    ShowAmbientDisplay,
    /// Don't do anything
    NoAction,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
