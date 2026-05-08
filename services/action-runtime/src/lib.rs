//! AuraOS Agentic Runtime — capability registry, intent routing, skill system
//!
//! Transforms the action runtime into a full Agentic OS layer.
//! Bridges intent and execution via the Aura Bus.

use aura_bus::client::OptionalBusClient;
use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};

// ═══════════════════════════════════════════════════════════════════════════════
// 1. ACTION SYSTEM (enhanced)
// ═══════════════════════════════════════════════════════════════════════════════

/// A structured action the OS can execute
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// Open an application by bundle ID
    OpenApp { app_id: String },
    /// Run an arbitrary shell command
    RunCommand { command: String, args: Vec<String> },
    /// Adjust a system setting (bus-native)
    SetSetting { domain: String, key: String, value: String },
    /// Query system state (bus-native where possible)
    QueryState { key: String },
    /// Open a URL in the default browser
    OpenUrl { url: String },
    /// Open a file or directory path
    OpenPath { path: String },
    /// Send a bus message directly
    BusMessage { topic: String, payload: serde_json::Value },
    /// Execute a named skill from the skill store
    ExecuteSkill { skill_name: String },
    /// Execute a sequence of actions
    Chain { actions: Vec<Action> },
    /// Conditionally execute a branch
    Conditional {
        condition: String,
        then_branch: Box<Action>,
        #[serde(skip_serializing_if = "Option::is_none")]
        else_branch: Option<Box<Action>>,
    },
}

/// Result of executing an action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
}

impl ActionResult {
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            payload: None,
        }
    }
    pub fn ok_with_payload(message: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            success: true,
            message: message.into(),
            payload: Some(payload),
        }
    }
    pub fn err(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            payload: None,
        }
    }
}

/// Executes actions — bus-native for AuraOS services, fallback to host commands
pub struct ActionExecutor;

impl ActionExecutor {
    /// Execute an action with no external context (backward-compatible)
    pub fn execute(action: &Action) -> ActionResult {
        Self::execute_with_context(action, None, None)
    }

    /// Execute an action with optional skill store and bus client
    pub fn execute_with_context(
        action: &Action,
        skill_store: Option<&SkillStore>,
        bus: Option<&mut OptionalBusClient>,
    ) -> ActionResult {
        match action {
            Action::OpenApp { app_id } => Self::open_app(app_id),
            Action::RunCommand { command, args } => Self::run_command(command, args),
            Action::SetSetting { domain, key, value } => Self::set_setting(domain, key, value),
            Action::QueryState { key } => Self::query_state(key),
            Action::OpenUrl { url } => Self::open_url(url),
            Action::OpenPath { path } => Self::open_path(path),
            Action::BusMessage { topic, payload } => Self::send_bus_message(topic, payload),
            Action::ExecuteSkill { skill_name } => {
                Self::execute_skill(skill_name, skill_store, bus)
            }
            Action::Chain { actions } => Self::execute_chain(actions, skill_store, bus),
            Action::Conditional {
                condition,
                then_branch,
                else_branch,
            } => {
                let eval = Self::eval_condition(condition);
                let branch: Option<&Action> = if eval {
                    Some(&**then_branch)
                } else {
                    else_branch.as_deref()
                };
                match branch {
                    Some(b) => Self::execute_with_context(b, skill_store, bus),
                    None => ActionResult::ok("Condition evaluated to false with no else branch"),
                }
            }
        }
    }

    fn execute_skill(
        skill_name: &str,
        skill_store: Option<&SkillStore>,
        mut bus: Option<&mut OptionalBusClient>,
    ) -> ActionResult {
        let store = match skill_store {
            Some(s) => s,
            None => return ActionResult::err("Skill store not available"),
        };
        let skill = match store.find(skill_name) {
            Some(s) => s,
            None => return ActionResult::err(format!("Skill not found: {skill_name}")),
        };

        let mut results = Vec::new();
        for action in &skill.actions {
            if let Some(ref mut b) = bus {
                b.publish(&action.topic, action.payload.clone());
            }
            results.push(format!("{}", action.topic));
        }
        ActionResult::ok(format!(
            "Executed skill '{}': published to {}",
            skill_name,
            results.join(", ")
        ))
    }

    fn execute_chain(
        actions: &[Action],
        skill_store: Option<&SkillStore>,
        mut bus: Option<&mut OptionalBusClient>,
    ) -> ActionResult {
        let mut last = ActionResult::ok("Empty chain");
        if let Some(ref mut b) = bus {
            for a in actions {
                last = Self::execute_with_context(a, skill_store, Some(b));
                if !last.success {
                    return ActionResult::err(format!("Chain failed: {}", last.message));
                }
            }
        } else {
            for a in actions {
                last = Self::execute_with_context(a, skill_store, None);
                if !last.success {
                    return ActionResult::err(format!("Chain failed: {}", last.message));
                }
            }
        }
        last
    }

    fn eval_condition(condition: &str) -> bool {
        let c = condition.trim();
        if c.eq_ignore_ascii_case("true") {
            return true;
        }
        if c.eq_ignore_ascii_case("false") {
            return false;
        }
        // Treat any successful state query as "true"
        Self::query_state(c).success
    }

    // ── App launching ───────────────────────────────────────────────────────────

    fn open_app(app_id: &str) -> ActionResult {
        let (cmd, args) = match app_id {
            "com.auraos.terminal" | "terminal" => {
                if which("aura-terminal") {
                    ("aura-terminal", vec![])
                } else {
                    ("x-terminal-emulator", vec![])
                }
            }
            "com.auraos.files" | "files" | "file_manager" => {
                if which("aura-files") {
                    ("aura-files", vec![])
                } else {
                    (
                        "xdg-open",
                        vec![std::env::var("HOME").unwrap_or_else(|_| ".".into())],
                    )
                }
            }
            "com.auraos.settings" | "settings" => {
                if which("aura-settings") {
                    ("aura-settings", vec!["list".into()])
                } else {
                    ("gnome-control-center", vec![])
                }
            }
            "com.auraos.browser" | "browser" | "web" => {
                ("xdg-open", vec!["https://".into()])
            }
            "com.auraos.calculator" | "calculator" => ("gnome-calculator", vec![]),
            "com.auraos.calendar" | "calendar" => {
                ("xdg-open", vec!["https://calendar.google.com".into()])
            }
            _ => return ActionResult::err(format!("Unknown app: {app_id}")),
        };

        match Self::spawn_detached(cmd, &args) {
            Ok(_) => ActionResult::ok(format!("Opened {app_id}")),
            Err(e) => ActionResult::err(format!("Failed to open {app_id}: {e}")),
        }
    }

    // ── Command execution ───────────────────────────────────────────────────────

    fn run_command(command: &str, args: &[String]) -> ActionResult {
        match Self::spawn_detached(command, args) {
            Ok(_) => ActionResult::ok(format!("Running {command}")),
            Err(e) => ActionResult::err(format!("Failed to run {command}: {e}")),
        }
    }

    // ── Settings — bus-native with host fallback ─────────────────────────────────

    fn set_setting(domain: &str, key: &str, value: &str) -> ActionResult {
        match (domain, key) {
            ("display", "brightness") => {
                let percent = parse_percent(value);
                Self::try_bus_then_fallback(
                    "display.set_brightness",
                    serde_json::json!({ "level": percent as f32 / 100.0 }),
                    || Self::host_brightnessctl(percent),
                )
            }
            ("display", "night_mode") | ("display", "night_light") => {
                let enable = parse_bool(value);
                Self::try_bus_then_fallback(
                    "display.toggle_night_light",
                    serde_json::json!({}),
                    || {
                        if which("gsettings") {
                            let _ = Command::new("gsettings")
                                .args([
                                    "set",
                                    "org.gnome.settings-daemon.plugins.color",
                                    "night-light-enabled",
                                    &enable.to_string(),
                                ])
                                .output();
                        }
                        ActionResult::ok(format!(
                            "Night mode {}",
                            if enable { "enabled" } else { "disabled" }
                        ))
                    },
                )
            }

            ("audio", "volume") => {
                let percent = parse_percent(value);
                Self::try_bus_then_fallback(
                    "audio.set_volume",
                    serde_json::json!({
                        "device_id": "alsa-master",
                        "volume": percent as f32 / 100.0
                    }),
                    || Self::host_pactl_volume(percent),
                )
            }
            ("audio", "mute") => {
                let muted = parse_bool(value);
                Self::try_bus_then_fallback(
                    "audio.set_mute",
                    serde_json::json!({ "device_id": "alsa-master", "muted": muted }),
                    || Self::host_pactl_mute(muted),
                )
            }

            ("network", "wifi") => {
                if value.to_lowercase() == "on" || value.to_lowercase() == "enable" {
                    Self::send_bus_message("network.wifi.scan", &serde_json::Value::Null)
                } else if value.to_lowercase() == "off" || value.to_lowercase() == "disable" {
                    ActionResult::ok("WiFi disable not yet implemented via bus")
                } else {
                    Self::send_bus_message(
                        "network.wifi.connect",
                        &serde_json::json!({ "ssid": value }),
                    )
                }
            }

            ("settings", store_key) => Self::send_bus_message(
                "settings.set",
                &serde_json::json!({
                    "key": store_key,
                    "value": parse_json_value(value),
                }),
            ),

            ("power", "profile") => Self::send_bus_message(
                "settings.set",
                &serde_json::json!({
                    "key": "aura.power.profile",
                    "value": value,
                }),
            ),

            ("bluetooth", "scan") => {
                Self::send_bus_message("bluetooth.scan", &serde_json::Value::Null)
            }

            ("idle", "dim_timeout")
            | ("idle", "lock_timeout")
            | ("idle", "suspend_timeout") => Self::send_bus_message(
                "idle.configure",
                &serde_json::json!({
                    "dim_after_secs": parse_seconds(value, 120),
                    "lock_after_secs": parse_seconds(value, 300),
                    "suspend_after_secs": parse_seconds(value, 600),
                }),
            ),

            ("clipboard", "set") => Self::send_bus_message(
                "clipboard.set_text",
                &serde_json::json!({
                    "text": value,
                    "source_app": "companion",
                }),
            ),

            ("usb", "eject") => {
                Self::send_bus_message("usb.eject", &serde_json::json!({ "device": value }))
            }

            ("update", "check") => {
                Self::send_bus_message("update.check", &serde_json::Value::Null)
            }
            ("update", "apply") => {
                Self::send_bus_message("update.apply", &serde_json::Value::Null)
            }
            ("update", "channel") => Self::send_bus_message(
                "update.set_channel",
                &serde_json::json!({ "channel": value }),
            ),

            ("bundle", "install") => Self::send_bus_message(
                "bundle.install",
                &serde_json::json!({ "path": value }),
            ),
            ("bundle", "uninstall") => Self::send_bus_message(
                "bundle.uninstall",
                &serde_json::json!({ "bundle_id": value }),
            ),

            ("llm", "load") => {
                Self::send_bus_message("llm.load", &serde_json::json!({ "model": value }))
            }
            ("llm", "unload") => {
                Self::send_bus_message("llm.unload", &serde_json::Value::Null)
            }

            ("session", "lock") => {
                Self::send_bus_message("session.lock", &serde_json::Value::Null)
            }
            ("session", "logout") => {
                Self::send_bus_message("session.logout", &serde_json::Value::Null)
            }

            _ => ActionResult::err(format!("Unsupported setting: {domain}.{key} = {value}")),
        }
    }

    // ── State queries ───────────────────────────────────────────────────────────

    fn query_state(key: &str) -> ActionResult {
        match key {
            "time" | "current_time" => {
                let now = chrono::Local::now();
                ActionResult::ok_with_payload(
                    format!("It is {}", now.format("%I:%M %p on %A, %B %d")),
                    serde_json::json!({
                        "hour": now.hour(),
                        "minute": now.minute(),
                        "weekday": now.weekday().to_string(),
                        "formatted": now.format("%I:%M %p").to_string(),
                    }),
                )
            }
            "battery" | "battery_level" => match std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity")
            {
                Ok(cap) => {
                    let level = cap.trim();
                    ActionResult::ok_with_payload(
                        format!("Battery at {level}%"),
                        serde_json::json!({ "level": level.parse::<u8>().unwrap_or(0) }),
                    )
                }
                Err(_) => ActionResult::err("No battery information available"),
            },
            "date" | "today" => {
                let now = chrono::Local::now();
                ActionResult::ok_with_payload(
                    format!("Today is {}", now.format("%A, %B %d, %Y")),
                    serde_json::json!({ "date": now.format("%Y-%m-%d").to_string() }),
                )
            }
            "uptime" => match std::fs::read_to_string("/proc/uptime") {
                Ok(uptime) => {
                    let secs = uptime
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0) as u64;
                    let hours = secs / 3600;
                    let mins = (secs % 3600) / 60;
                    ActionResult::ok_with_payload(
                        format!("System up for {hours}h {mins}m"),
                        serde_json::json!({ "seconds": secs, "hours": hours, "minutes": mins }),
                    )
                }
                Err(_) => ActionResult::err("Cannot read uptime"),
            },
            "wifi" | "network" => {
                Self::send_bus_message("network.status", &serde_json::Value::Null)
            }
            "display" => Self::send_bus_message("display.status", &serde_json::Value::Null),
            "audio" => Self::send_bus_message("audio.get_status", &serde_json::Value::Null),
            "bluetooth" => Self::send_bus_message("bluetooth.devices", &serde_json::Value::Null),
            "notifications" => {
                Self::send_bus_message("notification.list", &serde_json::Value::Null)
            }
            "clipboard" => Self::send_bus_message("clipboard.get", &serde_json::Value::Null),
            "idle" => Self::send_bus_message("idle.status", &serde_json::Value::Null),
            "thermal" | "temperature" => {
                match std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp") {
                    Ok(temp) => {
                        let c = temp.trim().parse::<i64>().unwrap_or(0) / 1000;
                        ActionResult::ok_with_payload(
                            format!("System temperature: {c}°C"),
                            serde_json::json!({ "temp_c": c }),
                        )
                    }
                    Err(_) => ActionResult::err("No thermal information available"),
                }
            }
            "power" => Self::send_bus_message("power.status", &serde_json::Value::Null),
            "time_sync" | "ntp" => {
                Self::send_bus_message("time.sync_status", &serde_json::Value::Null)
            }
            "usb" | "usb_devices" => {
                Self::send_bus_message("usb.devices", &serde_json::Value::Null)
            }
            "bundles" | "apps" | "installed_apps" => {
                Self::send_bus_message("bundle.list", &serde_json::Value::Null)
            }
            "update" | "updates" | "system_update" => {
                Self::send_bus_message("update.status", &serde_json::Value::Null)
            }
            "llm" | "ai_status" | "model_status" => {
                Self::send_bus_message("llm.status", &serde_json::Value::Null)
            }
            "presence" | "user_presence" => {
                Self::send_bus_message("presence.status", &serde_json::Value::Null)
            }
            _ => ActionResult::err(format!("Unknown state query: {key}")),
        }
    }

    // ── URL / Path ──────────────────────────────────────────────────────────────

    fn open_url(url: &str) -> ActionResult {
        match Self::spawn_detached("xdg-open", &[url.to_string()]) {
            Ok(_) => ActionResult::ok(format!("Opened {url}")),
            Err(e) => ActionResult::err(format!("Failed to open URL: {e}")),
        }
    }

    fn open_path(path: &str) -> ActionResult {
        match Self::spawn_detached("xdg-open", &[path.to_string()]) {
            Ok(_) => ActionResult::ok(format!("Opened {path}")),
            Err(e) => ActionResult::err(format!("Failed to open path: {e}")),
        }
    }

    // ── Bus message sender ──────────────────────────────────────────────────────

    fn send_bus_message(topic: &str, payload: &serde_json::Value) -> ActionResult {
        if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
            use std::io::Write;
            let msg = serde_json::json!({ "topic": topic, "data": payload });
            if writeln!(&stream, "{}", msg).is_ok() {
                return ActionResult::ok(format!("Sent {topic}"));
            }
        }
        ActionResult::err(format!("Bus unavailable, cannot send {topic}"))
    }

    // ── Helpers ─────────────────────────────────────────────────────────────────

    fn try_bus_then_fallback<F>(topic: &str, payload: serde_json::Value, fallback: F) -> ActionResult
    where
        F: FnOnce() -> ActionResult,
    {
        let bus_result = Self::send_bus_message(topic, &payload);
        if bus_result.success {
            bus_result
        } else {
            fallback()
        }
    }

    fn host_brightnessctl(percent: u8) -> ActionResult {
        match Command::new("brightnessctl")
            .args(["set", &format!("{percent}%")])
            .output()
        {
            Ok(out) if out.status.success() => {
                ActionResult::ok(format!("Brightness set to {percent}%"))
            }
            Ok(out) => ActionResult::err(format!(
                "brightnessctl: {}",
                String::from_utf8_lossy(&out.stderr)
            )),
            Err(e) => ActionResult::err(format!("Cannot adjust brightness: {e}")),
        }
    }

    fn host_pactl_volume(percent: u8) -> ActionResult {
        match Command::new("pactl")
            .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{percent}%")])
            .output()
        {
            Ok(out) if out.status.success() => {
                ActionResult::ok(format!("Volume set to {percent}%"))
            }
            Ok(out) => ActionResult::err(format!(
                "pactl: {}",
                String::from_utf8_lossy(&out.stderr)
            )),
            Err(e) => ActionResult::err(format!("Cannot adjust volume: {e}")),
        }
    }

    fn host_pactl_mute(muted: bool) -> ActionResult {
        let state = if muted { "mute" } else { "unmute" };
        match Command::new("pactl")
            .args(["set-sink-mute", "@DEFAULT_SINK@", state])
            .output()
        {
            Ok(out) if out.status.success() => {
                ActionResult::ok(format!("Audio {state}d"))
            }
            Ok(out) => ActionResult::err(format!(
                "pactl: {}",
                String::from_utf8_lossy(&out.stderr)
            )),
            Err(e) => ActionResult::err(format!("Cannot mute audio: {e}")),
        }
    }

    fn spawn_detached(cmd: &str, args: &[String]) -> Result<(), std::io::Error> {
        Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 2. CAPABILITY REGISTRY
// ═══════════════════════════════════════════════════════════════════════════════

/// A parameter expected by a capability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "type")]
    pub param_type: String,
}

/// A capability advertised by a service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub service: String,
    pub action: String,
    pub description: String,
    pub parameters: Vec<Parameter>,
}

/// A matched capability with score and extracted parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityMatch {
    pub capability: Capability,
    pub score: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extracted_params: Option<serde_json::Value>,
}

/// In-memory registry of service capabilities
#[derive(Debug, Clone, Default)]
pub struct CapabilityRegistry {
    capabilities: HashMap<String, Vec<Capability>>,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new capability
    pub fn register(&mut self, capability: Capability) {
        self.capabilities
            .entry(capability.service.clone())
            .or_default()
            .push(capability);
    }

    /// Find capabilities matching the given intent using keyword scoring
    pub fn find_capability(&self, intent: &str) -> Vec<CapabilityMatch> {
        let intent_lower = intent.to_lowercase();
        let intent_words: Vec<&str> = intent_lower.split_whitespace().collect();
        let mut matches = Vec::new();

        for caps in self.capabilities.values() {
            for cap in caps {
                let mut score = 0.0f32;
                let desc_lower = cap.description.to_lowercase();
                let action_lower = cap.action.to_lowercase();
                let desc_words: Vec<&str> = desc_lower.split_whitespace().collect();

                // Word overlap with description
                for word in &intent_words {
                    if desc_words.contains(word) {
                        score += 1.0;
                    }
                }

                // Action name similarity
                if action_lower.contains(&intent_lower) || intent_lower.contains(&action_lower) {
                    score += 3.0;
                }

                // Action keyword fragments
                for frag in action_lower.split('_') {
                    if !frag.is_empty() && intent_lower.contains(frag) {
                        score += 1.5;
                    }
                }

                if score > 0.0 {
                    let params = self.extract_params(intent, &cap.parameters);
                    matches.push(CapabilityMatch {
                        capability: cap.clone(),
                        score,
                        extracted_params: Some(serde_json::Value::Object(params)),
                    });
                }
            }
        }

        matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        matches
    }

    fn extract_params(
        &self,
        intent: &str,
        params: &[Parameter],
    ) -> serde_json::Map<String, serde_json::Value> {
        let mut map = serde_json::Map::new();
        let intent_lower = intent.to_lowercase();
        for param in params {
            if param.name == "query" {
                let triggers = ["play", "open", "run", "set", "turn", "dim", "show"];
                let mut found = false;
                for trigger in &triggers {
                    if let Some(pos) = intent_lower.find(trigger) {
                        let after = intent_lower[pos + trigger.len()..].trim();
                        if !after.is_empty() {
                            map.insert(
                                param.name.clone(),
                                serde_json::Value::String(after.to_string()),
                            );
                            found = true;
                            break;
                        }
                    }
                }
                if !found {
                    map.insert(
                        param.name.clone(),
                        serde_json::Value::String(intent.to_string()),
                    );
                }
            } else {
                map.insert(param.name.clone(), serde_json::Value::Null);
            }
        }
        map
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 3. SKILL SYSTEM
// ═══════════════════════════════════════════════════════════════════════════════

/// A single bus action inside a skill
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillAction {
    pub topic: String,
    pub payload: serde_json::Value,
}

/// A user-defined skill with trigger phrases and a sequence of actions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub triggers: Vec<String>,
    pub actions: Vec<SkillAction>,
}

/// In-memory store of loaded skills
#[derive(Debug, Clone, Default)]
pub struct SkillStore {
    skills: Vec<Skill>,
}

impl SkillStore {
    /// Load skills from the default directory (`~/.config/auraos/skills/`)
    pub fn load_default() -> Self {
        Self::load_from_dir(&Self::skills_dir())
    }

    /// Load all `.json` skills from a directory
    pub fn load_from_dir(dir: &std::path::Path) -> Self {
        let mut skills = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    match std::fs::read_to_string(&path) {
                        Ok(content) => match serde_json::from_str::<Skill>(&content) {
                            Ok(skill) => {
                                log::info!(
                                    "[skill-store] Loaded skill '{}' from {:?}",
                                    skill.name,
                                    path
                                );
                                skills.push(skill);
                            }
                            Err(e) => {
                                log::warn!("[skill-store] Invalid JSON in {:?}: {}", path, e)
                            }
                        },
                        Err(e) => {
                            log::warn!("[skill-store] Cannot read {:?}: {}", path, e)
                        }
                    }
                }
            }
        } else {
            log::debug!(
                "[skill-store] Skills directory {:?} not found, starting empty",
                dir
            );
        }
        Self { skills }
    }

    /// Default skills directory path
    pub fn skills_dir() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home)
            .join(".config")
            .join("auraos")
            .join("skills")
    }

    /// Find a skill by exact name
    pub fn find(&self, name: &str) -> Option<&Skill> {
        self.skills.iter().find(|s| s.name == name)
    }

    /// Find a skill whose trigger phrases match the given intent
    pub fn find_by_trigger(&self, intent: &str) -> Option<&Skill> {
        let intent_lower = intent.to_lowercase();
        self.skills.iter().find(|s| {
            s.triggers
                .iter()
                .any(|t| intent_lower.contains(&t.to_lowercase()))
        })
    }

    /// Return all loaded skills
    pub fn all(&self) -> &[Skill] {
        &self.skills
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 4. INTENT ROUTER
// ═══════════════════════════════════════════════════════════════════════════════

/// Routes natural-language intents to capabilities or skills
pub struct IntentRouter {
    registry: CapabilityRegistry,
    skill_store: SkillStore,
}

impl IntentRouter {
    pub fn new(registry: CapabilityRegistry, skill_store: SkillStore) -> Self {
        Self {
            registry,
            skill_store,
        }
    }

    /// Access the skill store (immutable)
    pub fn skill_store(&self) -> &SkillStore {
        &self.skill_store
    }

    /// Register a new capability into the internal registry
    pub fn register_capability(&mut self, cap: Capability) {
        self.registry.register(cap);
    }

    /// Route an intent string to the best matching skill or capability.
    /// Multi-part intents (split by " and ") are handled sequentially.
    pub fn route(&mut self, intent: &str, bus: &mut OptionalBusClient) {
        let parts: Vec<&str> = intent
            .split(" and ")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        for part in &parts {
            // 1. Skills take priority
            if let Some(skill) = self.skill_store.find_by_trigger(part) {
                log::info!(
                    "[intent-router] Matched skill '{}' for intent '{}'",
                    skill.name,
                    part
                );
                bus.publish(
                    "agent.intent_matched",
                    serde_json::json!({
                        "intent": part,
                        "match_type": "skill",
                        "skill": skill.name,
                    }),
                );
                for action in &skill.actions {
                    bus.publish(&action.topic, action.payload.clone());
                }
                continue;
            }

            // 2. Fall back to capability registry
            let matches = self.registry.find_capability(part);
            if let Some(best) = matches.first() {
                log::info!(
                    "[intent-router] Matched capability {}.{} for intent '{}'",
                    best.capability.service,
                    best.capability.action,
                    part
                );
                bus.publish(
                    "agent.intent_matched",
                    serde_json::json!({
                        "intent": part,
                        "match_type": "capability",
                        "service": best.capability.service,
                        "action": best.capability.action,
                        "parameters": best.extracted_params,
                        "score": best.score,
                    }),
                );
            } else {
                log::warn!("[intent-router] No match for intent '{}'", part);
                bus.publish(
                    "agent.intent_failed",
                    serde_json::json!({
                        "intent": part,
                        "reason": "no matching capability or skill",
                    }),
                );
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Parsing helpers
// ═══════════════════════════════════════════════════════════════════════════════

fn parse_percent(value: &str) -> u8 {
    value
        .trim_end_matches('%')
        .parse::<u8>()
        .unwrap_or(50)
        .clamp(0, 100)
}

fn parse_bool(value: &str) -> bool {
    let lower = value.to_lowercase();
    matches!(lower.as_str(), "true" | "on" | "1" | "yes" | "enable")
}

fn parse_seconds(value: &str, default: u64) -> u64 {
    value.parse::<u64>().unwrap_or(default)
}

fn parse_json_value(value: &str) -> serde_json::Value {
    serde_json::from_str(value).unwrap_or_else(|_| serde_json::Value::String(value.to_string()))
}

fn which(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_time_returns_success() {
        let result = ActionExecutor::execute(&Action::QueryState {
            key: "time".into(),
        });
        assert!(result.success);
        assert!(result.message.contains("It is"));
    }

    #[test]
    fn query_date_returns_success() {
        let result = ActionExecutor::execute(&Action::QueryState {
            key: "date".into(),
        });
        assert!(result.success);
        assert!(result.message.contains("Today is"));
    }

    #[test]
    fn unknown_app_returns_error() {
        let result = ActionExecutor::execute(&Action::OpenApp {
            app_id: "com.unknown.app".into(),
        });
        assert!(!result.success);
    }

    #[test]
    fn parse_percent_works() {
        assert_eq!(parse_percent("75%"), 75);
        assert_eq!(parse_percent("100"), 100);
        assert_eq!(parse_percent("abc"), 50);
    }

    #[test]
    fn parse_bool_works() {
        assert!(parse_bool("true"));
        assert!(parse_bool("ON"));
        assert!(parse_bool("yes"));
        assert!(!parse_bool("false"));
        assert!(!parse_bool("off"));
    }

    // ── Capability Registry tests ─────────────────────────────────────────────

    #[test]
    fn capability_registry_basic() {
        let mut reg = CapabilityRegistry::new();
        reg.register(Capability {
            service: "aura-audio".into(),
            action: "play_music".into(),
            description: "Play music by artist or genre".into(),
            parameters: vec![Parameter {
                name: "query".into(),
                param_type: "string".into(),
            }],
        });

        let matches = reg.find_capability("play some jazz");
        assert!(!matches.is_empty());
        assert_eq!(matches[0].capability.action, "play_music");
    }

    #[test]
    fn capability_registry_no_match() {
        let reg = CapabilityRegistry::new();
        let matches = reg.find_capability("do the impossible");
        assert!(matches.is_empty());
    }

    // ── Skill Store tests ─────────────────────────────────────────────────────

    #[test]
    fn skill_store_find_by_trigger() {
        let store = SkillStore {
            skills: vec![Skill {
                name: "work_mode".into(),
                triggers: vec!["focus mode".into(), "work time".into()],
                actions: vec![SkillAction {
                    topic: "notifications.set_mode".into(),
                    payload: serde_json::json!({"mode": "dnd"}),
                }],
            }],
        };
        assert!(store.find_by_trigger("focus mode").is_some());
        assert!(store.find_by_trigger("enter work time now").is_some());
        assert!(store.find_by_trigger("party time").is_none());
    }

    // ── Action Executor advanced tests ────────────────────────────────────────

    #[test]
    fn conditional_true_branch() {
        let result = ActionExecutor::execute(&Action::Conditional {
            condition: "true".into(),
            then_branch: Box::new(Action::QueryState { key: "time".into() }),
            else_branch: None,
        });
        assert!(result.success);
    }

    #[test]
    fn conditional_false_branch() {
        let result = ActionExecutor::execute(&Action::Conditional {
            condition: "false".into(),
            then_branch: Box::new(Action::OpenApp {
                app_id: "nonexistent".into(),
            }),
            else_branch: Some(Box::new(Action::QueryState { key: "date".into() })),
        });
        assert!(result.success);
        assert!(result.message.contains("Today is") || result.message.contains("false"));
    }

    #[test]
    fn chain_executes_sequentially() {
        let result = ActionExecutor::execute(&Action::Chain {
            actions: vec![
                Action::QueryState { key: "time".into() },
                Action::QueryState { key: "date".into() },
            ],
        });
        assert!(result.success);
    }

    #[test]
    fn chain_fails_on_error() {
        let result = ActionExecutor::execute(&Action::Chain {
            actions: vec![
                Action::QueryState { key: "time".into() },
                Action::OpenApp {
                    app_id: "unknown.app".into(),
                },
            ],
        });
        assert!(!result.success);
    }
}
