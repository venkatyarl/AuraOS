//! Session manager — owns all active sessions, handles switching

use crate::{
    FrozenSurface, SessionEvent, SessionState, SuspendReason, SwitchAnimation,
    UserSession, now_secs,
};
use std::collections::HashMap;

/// The single global session manager
pub struct SessionManager {
    /// All sessions: user_id → session
    sessions: HashMap<String, UserSession>,
    /// Currently active user (if any)
    active_user: Option<String>,
    /// Event bus (subscribers receive all session events)
    event_tx: std::sync::mpsc::Sender<SessionEvent>,
    /// Auto-suspend idle sessions after N seconds (0 = disabled)
    idle_timeout_secs: u64,
}

impl SessionManager {
    pub fn new(
        event_tx: std::sync::mpsc::Sender<SessionEvent>,
        idle_timeout_secs: u64,
    ) -> Self {
        Self {
            sessions: HashMap::new(),
            active_user: None,
            event_tx,
            idle_timeout_secs,
        }
    }

    /// Create a new session for a user
    pub fn create_session(
        &mut self,
        user_id: impl Into<String>,
        display_name: impl Into<String>,
    ) -> &UserSession {
        let user_id = user_id.into();
        let display_name = display_name.into();

        let mut session = UserSession::new(&user_id, &display_name);
        session.state = SessionState::Suspended; // starts suspended until activated

        self.sessions.insert(user_id.clone(), session);
        self.emit(SessionEvent::Created { user_id: user_id.clone() });

        self.sessions.get(&user_id).unwrap()
    }

    /// Switch to a user's session (suspend current, activate target)
    pub fn switch_to(
        &mut self,
        to_user_id: &str,
        animation: SwitchAnimation,
    ) -> Result<(), SessionError> {
        if !self.sessions.contains_key(to_user_id) {
            return Err(SessionError::UserNotFound(to_user_id.to_string()));
        }

        let from_user = self.active_user.clone();
        let switch_start = now_secs();

        // Emit switch start event
        self.emit(SessionEvent::SwitchStarted {
            from: from_user.clone().unwrap_or_default(),
            to: to_user_id.to_string(),
            animation,
        });

        // Suspend current session
        if let Some(ref from_id) = from_user {
            if let Some(session) = self.sessions.get_mut(from_id) {
                session.state = SessionState::Suspended;
                self.event_tx.send(SessionEvent::Suspended {
                    user_id: from_id.clone(),
                    reason: SuspendReason::UserSwitched,
                }).ok();
            }
        }

        // Activate target session
        if let Some(session) = self.sessions.get_mut(to_user_id) {
            session.state = SessionState::Active;
            session.touch();
        }
        self.active_user = Some(to_user_id.to_string());

        let elapsed_ms = (now_secs() - switch_start) * 1000;
        self.emit(SessionEvent::Activated {
            user_id: to_user_id.to_string(),
            from_user,
        });
        self.emit(SessionEvent::SwitchComplete {
            from: self.active_user.clone().unwrap_or_default(),
            to: to_user_id.to_string(),
            elapsed_ms,
        });

        log::info!(
            "Session switch complete: → {} in ~{}ms",
            to_user_id,
            elapsed_ms
        );

        Ok(())
    }

    /// Get the currently active session
    pub fn active_session(&self) -> Option<&UserSession> {
        self.active_user
            .as_ref()
            .and_then(|id| self.sessions.get(id))
    }

    /// Get a session by user ID
    pub fn get_session(&self, user_id: &str) -> Option<&UserSession> {
        self.sessions.get(user_id)
    }

    /// Get mutable session
    pub fn get_session_mut(&mut self, user_id: &str) -> Option<&mut UserSession> {
        self.sessions.get_mut(user_id)
    }

    /// Freeze a surface into the current active session
    pub fn freeze_surface(&mut self, surface: FrozenSurface) -> Result<(), SessionError> {
        let user_id = self
            .active_user
            .clone()
            .ok_or(SessionError::NoActiveSession)?;
        let session = self.sessions.get_mut(&user_id).ok_or(SessionError::NoActiveSession)?;
        session.surfaces.push(surface);
        Ok(())
    }

    /// Terminate a session (logout)
    pub fn terminate(&mut self, user_id: &str) -> Result<(), SessionError> {
        if !self.sessions.contains_key(user_id) {
            return Err(SessionError::UserNotFound(user_id.to_string()));
        }

        // If terminating the active user, clear active
        if self.active_user.as_deref() == Some(user_id) {
            self.active_user = None;
        }

        self.sessions.remove(user_id);
        self.emit(SessionEvent::Terminated { user_id: user_id.to_string() });
        log::info!("Session terminated: {user_id}");
        Ok(())
    }

    /// Check idle sessions and suspend any that have timed out
    pub fn check_idle(&mut self) {
        if self.idle_timeout_secs == 0 {
            return;
        }

        let idle_users: Vec<String> = self.sessions
            .iter()
            .filter(|(id, s)| {
                s.state == SessionState::Active
                    && Some(id.as_str()) != self.active_user.as_deref()
                    && s.idle_secs() > self.idle_timeout_secs
            })
            .map(|(id, _)| id.clone())
            .collect();

        for user_id in idle_users {
            if let Some(session) = self.sessions.get_mut(&user_id) {
                session.state = SessionState::Suspended;
                self.event_tx.send(SessionEvent::Suspended {
                    user_id: user_id.clone(),
                    reason: SuspendReason::IdleTimeout,
                }).ok();
                log::info!("Session suspended (idle): {user_id}");
            }
        }
    }

    /// All session IDs
    pub fn session_ids(&self) -> Vec<&str> {
        self.sessions.keys().map(|s| s.as_str()).collect()
    }

    /// Whether a session exists for this user
    pub fn has_session(&self, user_id: &str) -> bool {
        self.sessions.contains_key(user_id)
    }

    /// Get the active user ID
    pub fn active_user(&self) -> Option<&str> {
        self.active_user.as_deref()
    }

    /// Suspend the currently active session (user walked away)
    pub fn suspend_active(&mut self) {
        if let Some(ref user_id) = self.active_user.clone() {
            if let Some(session) = self.sessions.get_mut(user_id) {
                session.state = SessionState::Suspended;
                self.event_tx.send(SessionEvent::Suspended {
                    user_id: user_id.clone(),
                    reason: SuspendReason::Manual,
                }).ok();
                log::info!("Session suspended (presence away): {user_id}");
            }
            self.active_user = None;
        }
    }

    fn emit(&self, event: SessionEvent) {
        self.event_tx.send(event).ok();
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("user not found: {0}")]
    UserNotFound(String),
    #[error("no active session")]
    NoActiveSession,
    #[error("session already exists for user: {0}")]
    AlreadyExists(String),
}
