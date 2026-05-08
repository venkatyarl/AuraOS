//! AuraOS Adaptive Intelligence Engine
//!
//! Learns user behavior patterns from context events and proactively suggests
//! actions, auto-tunes system parameters, detects focus states, and pre-warms
//! likely-next applications.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// ──────────────────────────────
// Data structures
// ──────────────────────────────

/// A lightweight view of the user context extracted from `context.changed`.
#[derive(Debug, Clone, Default)]
pub struct UserContext {
    pub active_app: Option<String>,
    pub hour: u32,
    pub day_of_week: String,
    pub volume: Option<u8>,
    pub brightness: Option<u8>,
    pub dnd_enabled: Option<bool>,
    pub battery_percent: Option<u8>,
    pub charging: Option<bool>,
    pub typing_rate: Option<f32>, // keys per minute
    pub ram_free_mb: Option<u64>,
}

impl UserContext {
    /// Parse from the JSON payload published by `context.changed`.
    pub fn from_json(v: &Value) -> Self {
        let active_app = v
            .get("active_app")
            .and_then(|a| a.as_str())
            .map(String::from);

        let (hour, day_of_week) = v
            .get("time_context")
            .map(|tc| {
                let h = tc.get("hour").and_then(|h| h.as_u64()).unwrap_or(0) as u32;
                let d = tc
                    .get("day_of_week")
                    .and_then(|d| d.as_str())
                    .unwrap_or("Unknown");
                (h, d.to_string())
            })
            .unwrap_or((0, "Unknown".to_string()));

        let volume = v
            .get("volume")
            .and_then(|v| v.as_u64())
            .map(|v| v.clamp(0, 100) as u8);
        let brightness = v
            .get("brightness")
            .and_then(|v| v.as_u64())
            .map(|v| v.clamp(0, 100) as u8);
        let dnd_enabled = v.get("dnd_enabled").and_then(|v| v.as_bool());
        let battery_percent = v
            .get("battery_percent")
            .and_then(|v| v.as_u64())
            .map(|v| v.clamp(0, 100) as u8);
        let charging = v.get("charging").and_then(|v| v.as_bool());
        let typing_rate = v.get("typing_rate").and_then(|v| v.as_f64()).map(|f| f as f32);
        let ram_free_mb = v.get("ram_free_mb").and_then(|v| v.as_u64());

        Self {
            active_app,
            hour,
            day_of_week,
            volume,
            brightness,
            dnd_enabled,
            battery_percent,
            charging,
            typing_rate,
            ram_free_mb,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppUsagePattern {
    pub app_id: String,
    pub hour_distribution: [u32; 24],
    pub total_uses: u32,
    pub avg_duration_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusSession {
    pub app_id: String,
    pub start_hour: u32,
    pub duration_minutes: u32,
    pub day_of_week: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BehaviorPatterns {
    pub app_usage: Vec<AppUsagePattern>,
    /// from_app → [(to_app, count)]
    pub app_transitions: HashMap<String, Vec<(String, u32)>>,
    pub volume_prefs: [Option<u8>; 24],
    pub brightness_prefs: [Option<u8>; 24],
    pub dnd_hours: [u32; 24],
    pub focus_sessions: Vec<FocusSession>,
    pub last_updated: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: String,
    pub category: String,
    pub confidence: f32,
    pub action: Value,
    pub reason: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusState {
    Focused,
    Scattered,
    Idle,
}

impl std::fmt::Display for FocusState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FocusState::Focused => write!(f, "focused"),
            FocusState::Scattered => write!(f, "scattered"),
            FocusState::Idle => write!(f, "idle"),
        }
    }
}

// ──────────────────────────────
// BehaviorEngine
// ──────────────────────────────

pub struct BehaviorEngine {
    patterns: BehaviorPatterns,
    last_app: Option<String>,
    last_app_switch_ts: u64,
    app_session_start: u64,
    current_focus_app: Option<String>,
    current_focus_start: u64,
    total_observations: u32,
    cooldowns: HashMap<String, u64>, // category → until_ts
}

impl BehaviorEngine {
    pub fn new() -> Self {
        Self {
            patterns: BehaviorPatterns::default(),
            last_app: None,
            last_app_switch_ts: now_secs(),
            app_session_start: now_secs(),
            current_focus_app: None,
            current_focus_start: 0,
            total_observations: 0,
            cooldowns: HashMap::new(),
        }
    }

    pub fn load(path: &Path) -> Self {
        if let Ok(data) = std::fs::read_to_string(path) {
            if let Ok(patterns) = serde_json::from_str::<BehaviorPatterns>(&data) {
                return Self {
                    patterns,
                    last_app: None,
                    last_app_switch_ts: now_secs(),
                    app_session_start: now_secs(),
                    current_focus_app: None,
                    current_focus_start: 0,
                    total_observations: 0,
                    cooldowns: HashMap::new(),
                };
            }
        }
        Self::new()
    }

    pub fn save(&self, path: &Path) {
        let mut patterns = self.patterns.clone();
        patterns.last_updated = now_secs();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&patterns) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn patterns(&self) -> &BehaviorPatterns {
        &self.patterns
    }

    pub fn clear_patterns(&mut self) {
        self.patterns = BehaviorPatterns::default();
        self.total_observations = 0;
        self.cooldowns.clear();
    }

    pub fn total_observations(&self) -> u32 {
        self.total_observations
    }

    pub fn observe_context(&mut self, ctx: &UserContext) {
        self.total_observations += 1;
        let ts = now_secs();

        // App usage & transitions
        if let Some(ref app) = ctx.active_app {
            self.record_app_usage(app, ctx.hour, ts);
            if let Some(ref last) = self.last_app {
                if last != app {
                    self.record_transition(last.clone(), app.clone());
                    self.last_app_switch_ts = ts;
                }
            }
            self.last_app = Some(app.clone());
        }

        // Volume preference by hour
        if let Some(vol) = ctx.volume {
            self.patterns.volume_prefs[ctx.hour as usize] = Some(vol);
        }

        // Brightness preference by hour
        if let Some(br) = ctx.brightness {
            self.patterns.brightness_prefs[ctx.hour as usize] = Some(br);
        }

        // DND patterns
        if let Some(true) = ctx.dnd_enabled {
            self.patterns.dnd_hours[ctx.hour as usize] += 1;
        }

        // Focus sessions
        self.update_focus_session(ctx, ts);
    }

    fn record_app_usage(&mut self, app_id: &str, hour: u32, _ts: u64) {
        let hour = (hour as usize).min(23);
        if let Some(pattern) = self.patterns.app_usage.iter_mut().find(|p| p.app_id == app_id) {
            pattern.hour_distribution[hour] += 1;
            pattern.total_uses += 1;
            // Rough duration estimation since last switch
            let duration = now_secs().saturating_sub(self.app_session_start);
            let total = pattern.avg_duration_secs.saturating_mul((pattern.total_uses - 1) as u64);
            pattern.avg_duration_secs = (total + duration) / (pattern.total_uses as u64);
        } else {
            let mut distribution = [0u32; 24];
            distribution[hour] = 1;
            self.patterns.app_usage.push(AppUsagePattern {
                app_id: app_id.to_string(),
                hour_distribution: distribution,
                total_uses: 1,
                avg_duration_secs: 0,
            });
        }
        self.app_session_start = now_secs();
    }

    fn record_transition(&mut self, from: String, to: String) {
        let entries = self.patterns.app_transitions.entry(from).or_default();
        if let Some((_, count)) = entries.iter_mut().find(|(app, _)| app == &to) {
            *count += 1;
        } else {
            entries.push((to, 1));
        }
    }

    fn update_focus_session(&mut self, ctx: &UserContext, ts: u64) {
        match (&self.current_focus_app, &ctx.active_app) {
            (Some(focus_app), Some(current_app)) if focus_app == current_app => {
                // Still in same app; check if we've crossed the focus threshold
                let elapsed = ts.saturating_sub(self.current_focus_start);
                if elapsed >= 45 * 60 {
                    // Record a focus session once per 45-min block
                    let already_logged = self.patterns.focus_sessions.iter().any(|s| {
                        s.app_id == *focus_app
                            && s.start_hour == ctx.hour
                            && s.day_of_week == ctx.day_of_week
                    });
                    if !already_logged {
                        self.patterns.focus_sessions.push(FocusSession {
                            app_id: focus_app.clone(),
                            start_hour: ctx.hour,
                            duration_minutes: (elapsed / 60) as u32,
                            day_of_week: ctx.day_of_week.clone(),
                        });
                    }
                }
            }
            (_, Some(current_app)) => {
                // Switched to a new app — start tracking focus
                self.current_focus_app = Some(current_app.clone());
                self.current_focus_start = ts;
            }
            _ => {
                self.current_focus_app = None;
                self.current_focus_start = 0;
            }
        }
    }

    /// Boost confidence for a pattern category (user accepted a suggestion).
    pub fn boost_pattern(&mut self, _category: &str, _action: &Value) {
        // Statistical boost: increment a synthetic observation weight.
        self.total_observations = self.total_observations.saturating_add(5);
    }

    /// Reduce confidence and add cooldown (user rejected a suggestion).
    pub fn reduce_pattern(&mut self, category: &str, _action: &Value, cooldown_secs: u64) {
        let until = now_secs() + cooldown_secs;
        self.cooldowns.insert(category.to_string(), until);
        // We don't delete data — just suppress for a while.
    }

    pub fn is_on_cooldown(&self, category: &str) -> bool {
        self.cooldowns
            .get(category)
            .map(|&until| now_secs() < until)
            .unwrap_or(false)
    }

    /// Confidence for launching a specific app at a given hour.
    pub fn app_launch_confidence(&self, app_id: &str, hour: u32) -> f32 {
        if let Some(pattern) = self.patterns.app_usage.iter().find(|p| p.app_id == app_id) {
            let hour_count = pattern.hour_distribution[hour as usize] as f32;
            let total = pattern.total_uses.max(1) as f32;
            (hour_count / total).min(1.0)
        } else {
            0.0
        }
    }

    /// Most likely next app given the current app.
    pub fn likely_next_app(&self, current_app: &str) -> Option<(String, f32)> {
        let entries = self.patterns.app_transitions.get(current_app)?;
        let total: u32 = entries.iter().map(|(_, c)| c).sum();
        if total == 0 {
            return None;
        }
        let (next, count) = entries
            .iter()
            .max_by_key(|(_, c)| c)
            .cloned()
            .unwrap_or_else(|| (String::new(), 0));
        let confidence = (count as f32) / (total as f32);
        Some((next, confidence))
    }

    /// Confidence that DND should be enabled at this hour.
    pub fn dnd_confidence(&self, hour: u32) -> f32 {
        let hour_count = self.patterns.dnd_hours[hour as usize] as f32;
        let total = self.total_observations.max(1) as f32;
        (hour_count / total * 24.0).min(1.0) // Normalize by hour
    }
}

// ──────────────────────────────
// SuggestionEngine
// ──────────────────────────────

pub struct SuggestionEngine {
    last_suggestion_ts: HashMap<String, u64>, // category → ts
}

impl SuggestionEngine {
    pub fn new() -> Self {
        Self {
            last_suggestion_ts: HashMap::new(),
        }
    }

    /// Generate suggestions based on current context and learned patterns.
    /// Rate-limited to max 1 suggestion per 10 minutes per category.
    pub fn evaluate(
        &mut self,
        ctx: &UserContext,
        engine: &BehaviorEngine,
    ) -> Vec<Suggestion> {
        let mut suggestions = Vec::new();
        let ts = now_secs();

        // App launch suggestion
        if let Some(ref app) = ctx.active_app {
            if let Some((next_app, conf)) = engine.likely_next_app(app) {
                if conf > 0.6 && !engine.is_on_cooldown("app_launch") && self.can_suggest("app_launch", ts) {
                    suggestions.push(Suggestion {
                        id: format!("sugg-{}", ts),
                        category: "app_launch".to_string(),
                        confidence: conf,
                        action: serde_json::json!({
                            "type": "OpenApp",
                            "app": next_app,
                        }),
                        reason: format!("You often open {} after {}", next_app, app),
                        timestamp: ts,
                    });
                    self.last_suggestion_ts.insert("app_launch".to_string(), ts);
                }
            }
        }

        // DND suggestion
        let dnd_conf = engine.dnd_confidence(ctx.hour);
        if dnd_conf > 0.6 && !engine.is_on_cooldown("dnd") && self.can_suggest("dnd", ts) {
            if ctx.dnd_enabled == Some(false) || ctx.dnd_enabled.is_none() {
                suggestions.push(Suggestion {
                    id: format!("sugg-dnd-{}", ts),
                    category: "dnd".to_string(),
                    confidence: dnd_conf,
                    action: serde_json::json!({
                        "type": "notifications.set_mode",
                        "mode": "dnd",
                    }),
                    reason: format!("You typically enable DND around {}:00", ctx.hour),
                    timestamp: ts,
                });
                self.last_suggestion_ts.insert("dnd".to_string(), ts);
            }
        }

        // Brightness suggestion
        if let Some(pref) = engine.patterns().brightness_prefs[ctx.hour as usize] {
            if let Some(current) = ctx.brightness {
                let diff = (pref as i16 - current as i16).abs();
                if diff > 10 {
                    let conf = 0.7f32; // heuristic
                    if !engine.is_on_cooldown("brightness") && self.can_suggest("brightness", ts) {
                        suggestions.push(Suggestion {
                            id: format!("sugg-br-{}", ts),
                            category: "brightness".to_string(),
                            confidence: conf,
                            action: serde_json::json!({
                                "type": "display.set_brightness",
                                "value": pref,
                                "duration_sec": 30,
                            }),
                            reason: format!(
                                "You usually set brightness to {}% at this time",
                                pref
                            ),
                            timestamp: ts,
                        });
                        self.last_suggestion_ts.insert("brightness".to_string(), ts);
                    }
                }
            }
        }

        // Volume suggestion
        if let Some(pref) = engine.patterns().volume_prefs[ctx.hour as usize] {
            if let Some(current) = ctx.volume {
                let diff = (pref as i16 - current as i16).abs();
                if diff > 10 {
                    let conf = 0.7f32;
                    if !engine.is_on_cooldown("volume") && self.can_suggest("volume", ts) {
                        suggestions.push(Suggestion {
                            id: format!("sugg-vol-{}", ts),
                            category: "volume".to_string(),
                            confidence: conf,
                            action: serde_json::json!({
                                "type": "audio.set_volume",
                                "value": pref,
                            }),
                            reason: format!(
                                "You usually set volume to {}% at this time",
                                pref
                            ),
                            timestamp: ts,
                        });
                        self.last_suggestion_ts.insert("volume".to_string(), ts);
                    }
                }
            }
        }

        // Battery / power suggestion
        if let (Some(batt), Some(false)) = (ctx.battery_percent, ctx.charging) {
            if batt < 20 {
                let conf = 0.75f32;
                if !engine.is_on_cooldown("power") && self.can_suggest("power", ts) {
                    suggestions.push(Suggestion {
                        id: format!("sugg-pwr-{}", ts),
                        category: "power".to_string(),
                        confidence: conf,
                        action: serde_json::json!({
                            "type": "power.set_profile",
                            "profile": "power_save",
                        }),
                        reason: "Your battery is low and you usually charge now".to_string(),
                        timestamp: ts,
                    });
                    self.last_suggestion_ts.insert("power".to_string(), ts);
                }
            }
        }

        suggestions
    }

    fn can_suggest(&self, category: &str, now: u64) -> bool {
        self.last_suggestion_ts
            .get(category)
            .map(|&last| now.saturating_sub(last) >= 600) // 10 minutes
            .unwrap_or(true)
    }
}

// ──────────────────────────────
// AutoTuner
// ──────────────────────────────

pub struct AutoTuner {
    enabled: bool,
    last_auto_tune_ts: HashMap<String, u64>,
}

/// An auto-tune action ready to be published on the bus.
#[derive(Debug, Clone)]
pub struct TuneAction {
    pub topic: &'static str,
    pub payload: Value,
    pub description: String,
}

impl AutoTuner {
    pub fn new() -> Self {
        let enabled = std::env::var("AURA_ADAPTIVE_AUTO")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(false);
        Self {
            enabled,
            last_auto_tune_ts: HashMap::new(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn evaluate(&mut self, ctx: &UserContext, engine: &BehaviorEngine) -> Vec<TuneAction> {
        if !self.enabled {
            return Vec::new();
        }

        let mut actions = Vec::new();
        let ts = now_secs();

        // Auto-DND during learned DND hours
        let dnd_conf = engine.dnd_confidence(ctx.hour);
        if dnd_conf > 0.7 {
            if ctx.dnd_enabled == Some(false) || ctx.dnd_enabled.is_none() {
                if self.can_tune("dnd", ts) {
                    actions.push(TuneAction {
                        topic: "notifications.set_mode",
                        payload: serde_json::json!({"mode": "dnd", "reason": "adaptive"}),
                        description: "Auto-enabled DND based on learned pattern".to_string(),
                    });
                    self.last_auto_tune_ts.insert("dnd".to_string(), ts);
                }
            }
        }

        // Auto-brightness
        if let Some(pref) = engine.patterns().brightness_prefs[ctx.hour as usize] {
            if let Some(current) = ctx.brightness {
                if (pref as i16 - current as i16).abs() > 10 {
                    if self.can_tune("brightness", ts) {
                        actions.push(TuneAction {
                            topic: "display.set_brightness",
                            payload: serde_json::json!({
                                "value": pref,
                                "duration_sec": 30,
                                "reason": "adaptive",
                            }),
                            description: format!(
                                "Auto-adjusted brightness to {}% over 30s",
                                pref
                            ),
                        });
                        self.last_auto_tune_ts.insert("brightness".to_string(), ts);
                    }
                }
            }
        }

        // Auto-volume
        if let Some(pref) = engine.patterns().volume_prefs[ctx.hour as usize] {
            if let Some(current) = ctx.volume {
                if (pref as i16 - current as i16).abs() > 10 {
                    if self.can_tune("volume", ts) {
                        actions.push(TuneAction {
                            topic: "audio.set_volume",
                            payload: serde_json::json!({
                                "value": pref,
                                "reason": "adaptive",
                            }),
                            description: format!("Auto-adjusted volume to {}%", pref),
                        });
                        self.last_auto_tune_ts.insert("volume".to_string(), ts);
                    }
                }
            }
        }

        // Power profile
        let is_work_hour = ctx.hour >= 9 && ctx.hour <= 17;
        let has_focus = engine
            .patterns()
            .focus_sessions
            .iter()
            .any(|s| s.start_hour == ctx.hour && s.day_of_week == ctx.day_of_week);

        if has_focus && is_work_hour {
            if self.can_tune("power", ts) {
                actions.push(TuneAction {
                    topic: "power.set_profile",
                    payload: serde_json::json!({"profile": "performance", "reason": "adaptive"}),
                    description: "Switched to performance profile for work hours".to_string(),
                });
                self.last_auto_tune_ts.insert("power".to_string(), ts);
            }
        } else if !is_work_hour {
            if self.can_tune("power", ts) {
                actions.push(TuneAction {
                    topic: "power.set_profile",
                    payload: serde_json::json!({"profile": "power_save", "reason": "adaptive"}),
                    description: "Switched to power-save profile for idle hours".to_string(),
                });
                self.last_auto_tune_ts.insert("power".to_string(), ts);
            }
        }

        actions
    }

    fn can_tune(&self, category: &str, now: u64) -> bool {
        self.last_auto_tune_ts
            .get(category)
            .map(|&last| now.saturating_sub(last) >= 300) // 5 minutes
            .unwrap_or(true)
    }
}

// ──────────────────────────────
// FocusDetector
// ──────────────────────────────

pub struct FocusDetector {
    state: FocusState,
    state_since: u64,
    last_app: Option<String>,
    app_switch_times: Vec<u64>, // last N switch timestamps
    last_input_ts: u64,
    focus_app: Option<String>,
    focus_start: u64,
    break_suggested_at: u64,
}

#[derive(Debug, Clone)]
pub struct FocusChange {
    pub state: FocusState,
    pub previous_state: FocusState,
    pub duration_secs: u64,
    pub app: Option<String>,
}

impl FocusDetector {
    pub fn new() -> Self {
        let now = now_secs();
        Self {
            state: FocusState::Idle,
            state_since: now,
            last_app: None,
            app_switch_times: Vec::new(),
            last_input_ts: now,
            focus_app: None,
            focus_start: 0,
            break_suggested_at: 0,
        }
    }

    pub fn current_state(&self) -> FocusState {
        self.state
    }

    pub fn update(&mut self, ctx: &UserContext, ts: u64) -> Option<FocusChange> {
        // Track input
        if ctx.typing_rate.map(|r| r > 0.0).unwrap_or(false) {
            self.last_input_ts = ts;
        }

        // Track app switches
        if let Some(ref app) = ctx.active_app {
            if self.last_app.as_ref() != Some(app) {
                self.app_switch_times.push(ts);
                while self.app_switch_times.len() > 10 {
                    self.app_switch_times.remove(0);
                }
                self.last_app = Some(app.clone());
            }
        }

        // Determine state
        let idle_duration = ts.saturating_sub(self.last_input_ts);
        let switches_last_5min = self
            .app_switch_times
            .iter()
            .filter(|&&t| ts.saturating_sub(t) <= 300)
            .count();

        let new_state = if idle_duration > 300 {
            FocusState::Idle
        } else if switches_last_5min >= 4 {
            FocusState::Scattered
        } else if let Some(_app) = &ctx.active_app {
            // Same app for a while with input
            let in_app = self
                .app_switch_times
                .last()
                .map(|&last| ts.saturating_sub(last) > 60)
                .unwrap_or(true);
            if in_app && idle_duration < 60 {
                FocusState::Focused
            } else {
                FocusState::Scattered
            }
        } else {
            FocusState::Idle
        };

        if new_state != self.state {
            let duration = ts.saturating_sub(self.state_since);
            let change = FocusChange {
                state: new_state,
                previous_state: self.state,
                duration_secs: duration,
                app: ctx.active_app.clone(),
            };
            self.state = new_state;
            self.state_since = ts;

            if new_state == FocusState::Focused {
                self.focus_app = ctx.active_app.clone();
                self.focus_start = ts;
            }

            return Some(change);
        }

        // Check for break suggestion (45 min of focused work)
        if self.state == FocusState::Focused {
            let focus_duration = ts.saturating_sub(self.focus_start);
            if focus_duration >= 45 * 60 && ts.saturating_sub(self.break_suggested_at) > 45 * 60 {
                self.break_suggested_at = ts;
                // Return a synthetic FocusChange to trigger break suggestion
                return Some(FocusChange {
                    state: FocusState::Focused,
                    previous_state: FocusState::Focused,
                    duration_secs: focus_duration,
                    app: self.focus_app.clone(),
                });
            }
        }

        None
    }

    /// Check if camera-based focus detection is enabled (stub).
    pub fn camera_focus_enabled() -> bool {
        std::env::var("AURA_ADAPTIVE_CAMERA_FOCUS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(false)
    }
}

// ──────────────────────────────
// PredictiveLauncher
// ──────────────────────────────

pub struct PredictiveLauncher;

impl PredictiveLauncher {
    pub fn evaluate(ctx: &UserContext, engine: &BehaviorEngine) -> Option<(String, f32)> {
        let current_app = ctx.active_app.as_deref()?;
        let (next_app, confidence) = engine.likely_next_app(current_app)?;

        if confidence < 0.8 {
            return None;
        }

        // Conservative: require >2GB free RAM
        if let Some(ram) = ctx.ram_free_mb {
            if ram < 2048 {
                return None;
            }
        }

        Some((next_app, confidence))
    }
}

// ──────────────────────────────
// Utilities
// ──────────────────────────────

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn patterns_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home)
        .join(".config")
        .join("auraos")
        .join("adaptive")
        .join("patterns.json")
}
