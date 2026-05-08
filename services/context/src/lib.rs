//! AuraOS Predictive Context Engine
//!
//! Builds an in-memory context graph of what the user is doing and makes it
//! available to all apps via the Aura bus.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use chrono::{Datelike, Timelike};
use std::time::{SystemTime, UNIX_EPOCH};

/// A recently accessed file with timestamp.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContext {
    pub path: String,
    pub ts: u64,
}

/// A clipboard entry with timestamp.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub text: String,
    pub ts: u64,
}

/// Time-of-day context.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimeContext {
    pub time_of_day: String,
    pub day_of_week: String,
    pub hour: u32,
}

/// Full serializable snapshot of the context graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSnapshot {
    pub active_app: Option<String>,
    pub recent_files: Vec<FileContext>,
    pub clipboard_history: Vec<ClipboardEntry>,
    pub current_workspace: u32,
    pub time_context: TimeContext,
    pub user_presence: String,
    pub recent_commands: Vec<String>,
    pub location_context: String,
    pub timestamp: u64,
}

/// In-memory context graph tracking user activity.
pub struct ContextGraph {
    active_app: Option<String>,
    recent_files: VecDeque<FileContext>,
    clipboard_history: VecDeque<ClipboardEntry>,
    current_workspace: u32,
    user_presence: String,
    recent_commands: VecDeque<(String, u64)>,
    location_context: String,
    retention_secs: u64,
    clipboard_enabled: bool,
    last_time_context: TimeContext,
    dirty: bool,
}

impl ContextGraph {
    /// Create a new context graph, reading configuration from the environment.
    pub fn new() -> Self {
        let retention_hours: u64 = std::env::var("AURA_CONTEXT_RETENTION_HOURS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24);
        let clipboard_enabled: bool = std::env::var("AURA_CONTEXT_CLIPBOARD")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(true);
        Self::with_config(retention_hours, clipboard_enabled)
    }

    /// Create a graph with explicit configuration (useful for tests).
    pub fn with_config(retention_hours: u64, clipboard_enabled: bool) -> Self {
        let mut graph = Self {
            active_app: None,
            recent_files: VecDeque::new(),
            clipboard_history: VecDeque::new(),
            current_workspace: 1,
            user_presence: "active".to_string(),
            recent_commands: VecDeque::new(),
            location_context: "unknown".to_string(),
            retention_secs: retention_hours * 3600,
            clipboard_enabled,
            last_time_context: compute_time_context(),
            dirty: false,
        };
        graph.expire_old();
        graph
    }

    /// Update the graph from a bus event.
    ///
    /// Returns `true` if the graph was modified.
    pub fn update_from_event(&mut self, topic: &str, payload: Option<&Value>) -> bool {
        let Some(p) = payload else {
            return false;
        };
        let mut changed = false;

        match topic {
            "window.focused" => {
                if let Some(app) = p.get("app").and_then(|v| v.as_str()) {
                    self.active_app = Some(app.to_string());
                    changed = true;
                } else if let Some(app) = p.get("window").and_then(|v| v.as_str()) {
                    self.active_app = Some(app.to_string());
                    changed = true;
                }
            }
            "file.opened" => {
                if let Some(path) = p.get("path").and_then(|v| v.as_str()) {
                    self.recent_files.push_front(FileContext {
                        path: path.to_string(),
                        ts: now_secs(),
                    });
                    while self.recent_files.len() > 20 {
                        self.recent_files.pop_back();
                    }
                    changed = true;
                }
            }
            "clipboard.changed" => {
                if self.clipboard_enabled {
                    if let Some(text) = p.get("text").and_then(|v| v.as_str()) {
                        let trimmed = if text.len() > 1024 {
                            &text[..1024]
                        } else {
                            text
                        };
                        self.clipboard_history.push_front(ClipboardEntry {
                            text: trimmed.to_string(),
                            ts: now_secs(),
                        });
                        while self.clipboard_history.len() > 50 {
                            self.clipboard_history.pop_back();
                        }
                        changed = true;
                    }
                }
            }
            "presence.changed" => {
                if let Some(to) = p.get("to").and_then(|v| v.as_str()) {
                    self.user_presence = to.to_string();
                    changed = true;
                } else if let Some(state) = p.get("state").and_then(|v| v.as_str()) {
                    self.user_presence = state.to_string();
                    changed = true;
                }
            }
            "shell.command_executed" => {
                if let Some(cmd) = p.get("command").and_then(|v| v.as_str()) {
                    self.recent_commands
                        .push_front((cmd.to_string(), now_secs()));
                    while self.recent_commands.len() > 20 {
                        self.recent_commands.pop_back();
                    }
                    changed = true;
                }
            }
            "workspace.switched" => {
                if let Some(ws) = p.get("workspace").and_then(|v| v.as_u64()) {
                    self.current_workspace = ws as u32;
                    changed = true;
                }
            }
            "network.changed" => {
                if let Some(ssid) = p.get("ssid").and_then(|v| v.as_str()) {
                    self.location_context = infer_location(ssid);
                    changed = true;
                }
            }
            _ => {}
        }

        if changed {
            self.dirty = true;
            self.expire_old();
        }
        changed
    }

    /// Returns a serializable snapshot of the current context.
    pub fn snapshot(&self) -> ContextSnapshot {
        ContextSnapshot {
            active_app: self.active_app.clone(),
            recent_files: self.recent_files.iter().cloned().collect(),
            clipboard_history: self.clipboard_history.iter().cloned().collect(),
            current_workspace: self.current_workspace,
            time_context: self.last_time_context.clone(),
            user_presence: self.user_presence.clone(),
            recent_commands: self
                .recent_commands
                .iter()
                .map(|(c, _)| c.clone())
                .collect(),
            location_context: self.location_context.clone(),
            timestamp: now_secs(),
        }
    }

    /// Query a specific context key by name.
    pub fn query(&self, key: &str) -> Option<Value> {
        match key {
            "active_app" => self.active_app.as_ref().map(|v| Value::String(v.clone())),
            "recent_files" => {
                serde_json::to_value(self.recent_files.iter().cloned().collect::<Vec<_>>()).ok()
            }
            "clipboard_history" => {
                serde_json::to_value(self.clipboard_history.iter().cloned().collect::<Vec<_>>())
                    .ok()
            }
            "current_workspace" => Some(Value::Number(self.current_workspace.into())),
            "time_context" => serde_json::to_value(&self.last_time_context).ok(),
            "user_presence" => Some(Value::String(self.user_presence.clone())),
            "recent_commands" => serde_json::to_value(
                self.recent_commands
                    .iter()
                    .map(|(c, _)| c.clone())
                    .collect::<Vec<_>>(),
            )
            .ok(),
            "location_context" => Some(Value::String(self.location_context.clone())),
            _ => None,
        }
    }

    /// Remove entries older than the retention window.
    pub fn expire_old(&mut self) {
        let cutoff = now_secs().saturating_sub(self.retention_secs);
        self.recent_files.retain(|f| f.ts >= cutoff);
        self.clipboard_history.retain(|c| c.ts >= cutoff);
        self.recent_commands.retain(|(_, ts)| *ts >= cutoff);
    }

    /// Recompute the time context.
    ///
    /// Returns `true` if the time context changed (e.g. morning → afternoon).
    pub fn update_time_context(&mut self) -> bool {
        let new = compute_time_context();
        if new != self.last_time_context {
            self.last_time_context = new;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Reference to the current time context.
    pub fn time_context(&self) -> &TimeContext {
        &self.last_time_context
    }

    /// Mark the dirty flag as cleared.
    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    /// Check whether the graph has unpublished changes.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

fn compute_time_context() -> TimeContext {
    use chrono::Local;
    let now = Local::now();
    let hour = now.hour();
    let time_of_day = match hour {
        5..=11 => "morning",
        12..=16 => "afternoon",
        17..=21 => "evening",
        _ => "night",
    };
    let day_of_week = now.weekday().to_string();

    TimeContext {
        time_of_day: time_of_day.to_string(),
        day_of_week,
        hour,
    }
}

/// Guess location from Wi-Fi SSID name.
fn infer_location(ssid: &str) -> String {
    let lower = ssid.to_lowercase();
    if lower.contains("home")
        || lower.contains("house")
        || lower.contains("living")
    {
        "home".to_string()
    } else if lower.contains("office")
        || lower.contains("corp")
        || lower.contains("work")
        || lower.contains("enterprise")
    {
        "office".to_string()
    } else if lower.contains("guest")
        || lower.contains("hotel")
        || lower.contains("airport")
        || lower.contains("public")
    {
        "traveling".to_string()
    } else {
        "unknown".to_string()
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_focused_updates_active_app() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"app": "terminal"});
        assert!(graph.update_from_event("window.focused", Some(&payload)));
        assert_eq!(graph.snapshot().active_app, Some("terminal".to_string()));
    }

    #[test]
    fn test_file_opened_tracks_recent_files() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"path": "/home/user/doc.txt"});
        assert!(graph.update_from_event("file.opened", Some(&payload)));
        let snap = graph.snapshot();
        assert_eq!(snap.recent_files.len(), 1);
        assert_eq!(snap.recent_files[0].path, "/home/user/doc.txt");
    }

    #[test]
    fn test_presence_changed_updates_state() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"to": "away"});
        assert!(graph.update_from_event("presence.changed", Some(&payload)));
        assert_eq!(graph.snapshot().user_presence, "away");
    }

    #[test]
    fn test_shell_command_executed() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"command": "ls -la"});
        assert!(graph.update_from_event("shell.command_executed", Some(&payload)));
        let snap = graph.snapshot();
        assert_eq!(snap.recent_commands.len(), 1);
        assert_eq!(snap.recent_commands[0], "ls -la");
    }

    #[test]
    fn test_workspace_switched() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"workspace": 3});
        assert!(graph.update_from_event("workspace.switched", Some(&payload)));
        assert_eq!(graph.snapshot().current_workspace, 3);
    }

    #[test]
    fn test_network_location_inference() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"ssid": "MyHomeWiFi"});
        assert!(graph.update_from_event("network.changed", Some(&payload)));
        assert_eq!(graph.snapshot().location_context, "home");

        let payload = serde_json::json!({"ssid": "CorpNet-5G"});
        assert!(graph.update_from_event("network.changed", Some(&payload)));
        assert_eq!(graph.snapshot().location_context, "office");
    }

    #[test]
    fn test_query_specific_key() {
        let mut graph = ContextGraph::new();
        let payload = serde_json::json!({"app": "editor"});
        graph.update_from_event("window.focused", Some(&payload));
        assert_eq!(
            graph.query("active_app"),
            Some(Value::String("editor".to_string()))
        );
        assert_eq!(graph.query("nonexistent_key"), None);
    }

    #[test]
    fn test_clipboard_disabled() {
        let mut graph = ContextGraph::with_config(24, false);
        let payload = serde_json::json!({"text": "secret"});
        assert!(!graph.update_from_event("clipboard.changed", Some(&payload)));
        assert!(graph.snapshot().clipboard_history.is_empty());
    }

    #[test]
    fn test_clipboard_max_size() {
        let mut graph = ContextGraph::with_config(24, true);
        // Fill clipboard beyond 50 entries
        for i in 0..55 {
            let payload = serde_json::json!({"text": format!("entry {}", i)});
            graph.update_from_event("clipboard.changed", Some(&payload));
        }
        assert_eq!(graph.snapshot().clipboard_history.len(), 50);
    }

    #[test]
    fn test_clipboard_text_truncation() {
        let mut graph = ContextGraph::with_config(24, true);
        let huge = "x".repeat(2000);
        let payload = serde_json::json!({"text": huge});
        graph.update_from_event("clipboard.changed", Some(&payload));
        assert_eq!(graph.snapshot().clipboard_history[0].text.len(), 1024);
    }

    #[test]
    fn test_retention_expiry() {
        let mut graph = ContextGraph::new();
        // Manually inject an old file entry
        graph.recent_files.push_back(FileContext {
            path: "/old/file.txt".to_string(),
            ts: now_secs() - 86400 * 2, // 2 days old
        });
        graph.expire_old();
        let snap = graph.snapshot();
        assert!(snap.recent_files.iter().all(|f| f.path != "/old/file.txt"));
    }

    #[test]
    fn test_time_context_update() {
        let mut graph = ContextGraph::new();
        // Force a known time context
        graph.last_time_context = TimeContext {
            time_of_day: "night".to_string(),
            day_of_week: "Monday".to_string(),
            hour: 3,
        };
        // Updating should detect a change (since real time is unlikely 3am)
        let changed = graph.update_time_context();
        assert!(changed);
        assert_ne!(graph.time_context().time_of_day, "night");
    }

    #[test]
    fn test_snapshot_timestamp() {
        let graph = ContextGraph::new();
        let snap = graph.snapshot();
        assert!(snap.timestamp > 0);
    }
}
