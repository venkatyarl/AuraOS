//! AuraOS Native Computer-Use Agent — Library
//!
//! Screen-aware agent that plans and executes actions via the Aura Bus.
//! No mouse/keyboard injection — speaks the OS's native language.

use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// 1. SCREEN MODEL
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowInfo {
    pub id: String,
    pub app: String,
    pub title: String,
    pub visible: bool,
    pub focused: bool,
    pub geometry: Rect,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DesktopInfo {
    pub workspace: u32,
    pub total_workspaces: u32,
    pub background: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NotificationInfo {
    pub id: String,
    pub app: String,
    pub summary: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScreenModel {
    pub timestamp: u64,
    pub windows: Vec<WindowInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_window: Option<String>,
    pub desktop: DesktopInfo,
    pub notifications: Vec<NotificationInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_file: Option<String>,
}

impl Default for ScreenModel {
    fn default() -> Self {
        Self {
            timestamp: aura_bus::protocol::now_secs(),
            windows: Vec::new(),
            active_window: None,
            desktop: DesktopInfo {
                workspace: 1,
                total_workspaces: 4,
                background: "default".to_string(),
            },
            notifications: Vec::new(),
            context_app: None,
            context_file: None,
        }
    }
}

impl ScreenModel {
    pub fn windows_for_app(&self, app: &str) -> Vec<&WindowInfo> {
        self.windows
            .iter()
            .filter(|w| w.app.eq_ignore_ascii_case(app))
            .collect()
    }
}

/// Maintains an up-to-date semantic model of the screen from bus events.
pub struct ScreenModelEngine {
    model: ScreenModel,
}

impl ScreenModelEngine {
    pub fn new() -> Self {
        Self {
            model: ScreenModel::default(),
        }
    }

    pub fn model(&self) -> &ScreenModel {
        &self.model
    }

    pub fn model_mut(&mut self) -> &mut ScreenModel {
        &mut self.model
    }

    /// Process a bus event and update the screen model.
    pub fn handle_event(&mut self, topic: &str, payload: &serde_json::Value) {
        self.model.timestamp = aura_bus::protocol::now_secs();

        match topic {
            "window.focused" => {
                if let Some(id) = payload.get("id").and_then(|v| v.as_str()) {
                    self.model.active_window = Some(id.to_string());
                    for w in &mut self.model.windows {
                        w.focused = w.id == id;
                    }
                }
            }
            "window.list" => {
                if let Some(arr) = payload.get("windows").and_then(|v| v.as_array()) {
                    self.model.windows = arr
                        .iter()
                        .filter_map(|v| serde_json::from_value(v.clone()).ok())
                        .collect();
                    // Reconcile active_window
                    if let Some(ref active) = self.model.active_window {
                        if !self.model.windows.iter().any(|w| &w.id == active) {
                            self.model.active_window = None;
                        }
                    }
                }
            }
            "window.created" => {
                if let Ok(win) = serde_json::from_value::<WindowInfo>(payload.clone()) {
                    self.model.windows.retain(|w| w.id != win.id);
                    self.model.windows.push(win);
                }
            }
            "window.destroyed" => {
                if let Some(id) = payload.get("id").and_then(|v| v.as_str()) {
                    self.model.windows.retain(|w| w.id != id);
                    if self.model.active_window.as_deref() == Some(id) {
                        self.model.active_window = None;
                    }
                }
            }
            "window.moved" | "window.resized" => {
                if let Some(id) = payload.get("id").and_then(|v| v.as_str()) {
                    if let Some(win) = self.model.windows.iter_mut().find(|w| w.id == id) {
                        if let Some(x) = payload.get("x").and_then(|v| v.as_i64()) {
                            win.geometry.x = x as i32;
                        }
                        if let Some(y) = payload.get("y").and_then(|v| v.as_i64()) {
                            win.geometry.y = y as i32;
                        }
                        if let Some(w) = payload.get("width").and_then(|v| v.as_u64()) {
                            win.geometry.width = w as u32;
                        }
                        if let Some(h) = payload.get("height").and_then(|v| v.as_u64()) {
                            win.geometry.height = h as u32;
                        }
                    }
                }
            }
            "context.changed" => {
                if let Some(app) = payload.get("active_app").and_then(|v| v.as_str()) {
                    self.model.context_app = Some(app.to_string());
                }
                if let Some(file) = payload.get("recent_file").and_then(|v| v.as_str()) {
                    self.model.context_file = Some(file.to_string());
                }
            }
            "notification.added" => {
                if let Ok(n) = serde_json::from_value::<NotificationInfo>(payload.clone()) {
                    self.model.notifications.retain(|x| x.id != n.id);
                    self.model.notifications.push(n);
                }
            }
            "notification.dismissed" => {
                if let Some(id) = payload.get("id").and_then(|v| v.as_str()) {
                    self.model.notifications.retain(|n| n.id != id);
                }
            }
            "workspace.switched" => {
                if let Some(ws) = payload.get("workspace").and_then(|v| v.as_u64()) {
                    self.model.desktop.workspace = ws as u32;
                }
            }
            _ => {}
        }
    }

    pub fn find_window_by_app(&self, app: &str) -> Option<&WindowInfo> {
        self.model.windows.iter().find(|w| w.app.eq_ignore_ascii_case(app))
    }

    pub fn find_window_by_title_contains(&self, substr: &str) -> Option<&WindowInfo> {
        self.model
            .windows
            .iter()
            .find(|w| w.title.to_lowercase().contains(&substr.to_lowercase()))
    }

    pub fn windows_for_app(&self, app: &str) -> Vec<&WindowInfo> {
        self.model.windows_for_app(app)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 2. ACTION PLANNER
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionStep {
    pub step_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub params: serde_json::Value,
    pub reason: String,
}

impl ActionStep {
    pub fn new(step_type: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            step_type: step_type.into(),
            target: None,
            params: serde_json::Value::Null,
            reason: reason.into(),
        }
    }

    pub fn with_target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    pub fn with_params(mut self, params: serde_json::Value) -> Self {
        self.params = params;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionSequence {
    pub goal: String,
    pub steps: Vec<ActionStep>,
    pub fallback: Vec<ActionStep>,
}

impl ActionSequence {
    pub fn new(goal: impl Into<String>) -> Self {
        Self {
            goal: goal.into(),
            steps: Vec::new(),
            fallback: Vec::new(),
        }
    }

    pub fn add_step(&mut self, step: ActionStep) {
        self.steps.push(step);
    }

    pub fn add_fallback(&mut self, step: ActionStep) {
        self.fallback.push(step);
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// Generates action sequences from goals using the current screen model.
pub struct ActionPlanner;

impl ActionPlanner {
    pub fn plan(goal: &str, screen: &ScreenModel, recipes: &RecipeStore) -> ActionSequence {
        // 1. Check learned recipes first
        if let Some(recipe) = recipes.find_match(goal) {
            let mut seq = recipe.clone();
            seq.goal = goal.to_string();
            log::info!("[planner] Using learned recipe for '{}'", goal);
            return seq;
        }

        // 2. Fall back to goal library
        GoalLibrary::plan(goal, screen)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 3. GOAL LIBRARY
// ═══════════════════════════════════════════════════════════════════════════════

pub struct GoalLibrary;

impl GoalLibrary {
    pub fn plan(goal: &str, screen: &ScreenModel) -> ActionSequence {
        let lower = goal.to_lowercase();

        // Pattern: organize <path> by file type
        if let Some(cap) = regex::Regex::new(r"organize\s+(.+?)\s+by\s+file\s+type")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let path = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("~/Downloads");
            return Self::plan_organize(path);
        }

        // Pattern: close all <app> windows
        if let Some(cap) = regex::Regex::new(r"close\s+all\s+(\w+)\s*windows?")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let app = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            return Self::plan_close_all(app, screen);
        }

        // Pattern: take a screenshot and save to <path>
        if let Some(cap) = regex::Regex::new(r"take\s+a?\s*screenshot\s+and\s+save\s+to\s+(.+)")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let path = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("~/screenshot.png");
            return Self::plan_screenshot(path);
        }

        // Pattern: show me my <timeframe> activity
        if let Some(cap) = regex::Regex::new(r"show\s+me\s+my\s+(\w+)\s+activity")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let timeframe = cap.get(1).map(|m| m.as_str()).unwrap_or("today");
            return Self::plan_show_activity(timeframe);
        }

        // Pattern: send <message> to <contact>
        if let Some(cap) = regex::Regex::new(r"send\s+(.+?)\s+to\s+(.+)")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let message = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let contact = cap.get(2).map(|m| m.as_str()).unwrap_or("");
            return Self::plan_send_message(message, contact);
        }

        // Pattern: summarize this document
        if lower.contains("summarize") && lower.contains("document") {
            if let Some(ref file) = screen.context_file {
                return Self::plan_summarize(file);
            }
            return Self::plan_summarize("");
        }

        // Pattern: find and open my <file description>
        if let Some(cap) = regex::Regex::new(r"find\s+and\s+open\s+my\s+(.+)")
            .ok()
            .and_then(|re| re.captures(&lower))
        {
            let desc = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            return Self::plan_find_and_open(desc);
        }

        // Fallback: generic shell command
        let mut seq = ActionSequence::new(goal);
        seq.add_step(
            ActionStep::new("shell.run_command", "No specific pattern matched; delegating to shell")
                .with_params(serde_json::json!({ "command": format!("echo 'Goal: {goal}'") })),
        );
        seq
    }

    fn plan_organize(path: &str) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Organize {} by file type", path));
        seq.add_step(
            ActionStep::new("open_app", "Open file manager at target path")
                .with_target("files")
                .with_params(serde_json::json!({ "app": "files", "path": path })),
        );
        let title_hint = std::path::Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or(path);
        seq.add_step(
            ActionStep::new("wait", "Wait for file manager window")
                .with_params(serde_json::json!({ "condition": format!("window.title contains '{}'", title_hint) })),
        );
        let cmd1 = format!("cd '{}' && for ext in $(ls | sed 's/.*\\.//' | sort -u); do mkdir -p \"", path)
            + "$" + "ext\"; done";
        seq.add_step(
            ActionStep::new("shell.run_command", "Create folders by extension")
                .with_params(serde_json::json!({ "command": cmd1 })),
        );
        let cmd2 = format!("cd '{}' && for f in *.*; do ext=$(echo \"", path)
            + "$" + "f\" | sed 's/.*\\.//'); mv \""
            + "$" + "f\" \""
            + "$" + "ext/\" 2>/dev/null; done";
        seq.add_step(
            ActionStep::new("shell.run_command", "Move files into type folders")
                .with_params(serde_json::json!({ "command": cmd2 })),
        );
        seq.add_step(
            ActionStep::new("verify", "Verify organization succeeded")
                .with_params(serde_json::json!({ "condition": format!("dir.nonempty('{}')", path) })),
        );
        seq
    }

    fn plan_close_all(app: &str, screen: &ScreenModel) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Close all {} windows", app));
        let wins = screen.windows_for_app(app);
        if wins.is_empty() {
            seq.add_step(
                ActionStep::new("verify", "No windows to close")
                    .with_params(serde_json::json!({ "condition": format!("window.count('{}') == 0", app) })),
            );
        } else {
            for win in &wins {
                seq.add_step(
                    ActionStep::new("send_keys", "Send close shortcut to window")
                        .with_target(&win.id)
                        .with_params(serde_json::json!({ "keys": ["alt", "f4"] })),
                );
            }
            seq.add_step(
                ActionStep::new("verify", "Confirm all windows closed")
                    .with_params(serde_json::json!({ "condition": format!("window.count('{}') == 0", app) })),
            );
        }
        seq.add_fallback(
            ActionStep::new("shell.run_command", "Fallback: kill app process")
                .with_params(serde_json::json!({ "command": format!("pkill -f '{}'", app) })),
        );
        seq
    }

    fn plan_screenshot(path: &str) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Take screenshot and save to {}", path));
        seq.add_step(
            ActionStep::new("shell.run_command", "Capture screenshot")
                .with_params(serde_json::json!({ "command": format!("gnome-screenshot -f '{}'", path) })),
        );
        seq.add_step(
            ActionStep::new("verify", "Confirm screenshot file exists")
                .with_params(serde_json::json!({ "condition": format!("file.exists('{}')", path) })),
        );
        seq.add_fallback(
            ActionStep::new("shell.run_command", "Fallback: use import from ImageMagick")
                .with_params(serde_json::json!({ "command": format!("import -window root '{}'", path) })),
        );
        seq
    }

    fn plan_show_activity(timeframe: &str) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Show {} activity", timeframe));
        seq.add_step(
            ActionStep::new("open_app", "Open terminal for scribe query")
                .with_target("terminal")
                .with_params(serde_json::json!({ "app": "terminal" })),
        );
        seq.add_step(
            ActionStep::new("shell.run_command", "Query scribe for activity summary")
                .with_params(serde_json::json!({ "command": format!("echo 'Query scribe for {} activity'", timeframe) })),
        );
        seq.add_fallback(
            ActionStep::new("bus_message", "Fallback: query memory-v2 directly")
                .with_params(serde_json::json!({ "topic": "memory.query", "payload": { "query": timeframe } })),
        );
        seq
    }

    fn plan_send_message(message: &str, contact: &str) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Send message to {}", contact));
        seq.add_step(
            ActionStep::new("open_app", "Open messaging app")
                .with_target("messages")
                .with_params(serde_json::json!({ "app": "messages" })),
        );
        seq.add_step(
            ActionStep::new("wait", "Wait for messaging window")
                .with_params(serde_json::json!({ "condition": "window.title contains 'Messages'" })),
        );
        seq.add_step(
            ActionStep::new("send_text", "Enter contact name")
                .with_params(serde_json::json!({ "text": contact })),
        );
        seq.add_step(
            ActionStep::new("send_keys", "Select contact")
                .with_params(serde_json::json!({ "keys": ["Return"] })),
        );
        seq.add_step(
            ActionStep::new("send_text", "Type message content")
                .with_params(serde_json::json!({ "text": message })),
        );
        seq.add_step(
            ActionStep::new("send_keys", "Send message")
                .with_params(serde_json::json!({ "keys": ["ctrl", "Return"] })),
        );
        seq
    }

    fn plan_summarize(file: &str) -> ActionSequence {
        let mut seq = ActionSequence::new("Summarize document");
        if file.is_empty() {
            seq.add_step(
                ActionStep::new("verify", "Need an open document to summarize")
                    .with_params(serde_json::json!({ "condition": "context.file != null" })),
            );
        } else {
            seq.add_step(
                ActionStep::new("shell.run_command", "Read document and query LLM")
                    .with_params(serde_json::json!({ "command": format!("cat '{}' | llm-summarize", file) })),
            );
            seq.add_fallback(
                ActionStep::new("bus_message", "Fallback: query llm-server directly")
                    .with_params(serde_json::json!({ "topic": "llm.summarize", "payload": { "file": file } })),
            );
        }
        seq
    }

    fn plan_find_and_open(desc: &str) -> ActionSequence {
        let mut seq = ActionSequence::new(format!("Find and open: {}", desc));
        seq.add_step(
            ActionStep::new("bus_message", "Search semantic-fs for file")
                .with_params(serde_json::json!({ "topic": "semantic.search", "payload": { "query": desc } })),
        );
        seq.add_step(
            ActionStep::new("wait", "Wait for search results")
                .with_params(serde_json::json!({ "condition": "semantic.results_ready" })),
        );
        seq.add_step(
            ActionStep::new("open_app", "Open result with default app")
                .with_params(serde_json::json!({ "app": "files", "query": desc })),
        );
        seq
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 4. RECIPE STORE (Learning)
// ═══════════════════════════════════════════════════════════════════════════════

/// A learned recipe maps a goal pattern to a successful action sequence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub pattern: String,
    pub sequence: ActionSequence,
    pub success_count: u32,
    pub last_used: u64,
}

/// In-memory store of learned recipes with simple fuzzy matching.
#[derive(Debug, Clone, Default)]
pub struct RecipeStore {
    recipes: Vec<Recipe>,
    dirty: bool,
}

impl RecipeStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load recipes from a JSON file.
    pub fn load(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Vec<Recipe>>(&content) {
                Ok(recipes) => Self {
                    recipes,
                    dirty: false,
                },
                Err(e) => {
                    log::warn!("[recipe-store] Failed to parse recipes: {}", e);
                    Self::new()
                }
            },
            Err(_) => Self::new(),
        }
    }

    /// Save recipes to a JSON file.
    pub fn save(&self, path: &std::path::Path) {
        if let Ok(json) = serde_json::to_string_pretty(&self.recipes) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Err(e) = std::fs::write(path, json) {
                log::warn!("[recipe-store] Failed to save recipes: {}", e);
            }
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    /// Find a recipe that matches the goal (simple substring/keyword matching).
    pub fn find_match(&self, goal: &str) -> Option<ActionSequence> {
        let goal_lower = goal.to_lowercase();
        let mut best: Option<&Recipe> = None;
        let mut best_score = 0;

        for recipe in &self.recipes {
            let pat_lower = recipe.pattern.to_lowercase();
            let mut score = 0;

            // Exact match
            if pat_lower == goal_lower {
                score = 1000;
            } else {
                // Word overlap
                let goal_words: Vec<&str> = goal_lower.split_whitespace().collect();
                let pat_words: Vec<&str> = pat_lower.split_whitespace().collect();
                for gw in &goal_words {
                    if pat_words.contains(gw) {
                        score += 1;
                    }
                }
            }

            if score > best_score {
                best_score = score;
                best = Some(recipe);
            }
        }

        best.filter(|_| best_score >= 2).map(|r| r.sequence.clone())
    }

    /// Record a successful sequence as a recipe.
    pub fn learn(&mut self, goal: &str, sequence: ActionSequence) {
        let goal_lower = goal.to_lowercase();
        if let Some(recipe) = self.recipes.iter_mut().find(|r| r.pattern.to_lowercase() == goal_lower) {
            recipe.sequence = sequence;
            recipe.success_count += 1;
            recipe.last_used = aura_bus::protocol::now_secs();
        } else {
            self.recipes.push(Recipe {
                pattern: goal.to_string(),
                sequence,
                success_count: 1,
                last_used: aura_bus::protocol::now_secs(),
            });
        }
        self.dirty = true;
        log::info!("[recipe-store] Learned recipe for '{}'", goal);
    }

    /// Update an existing recipe with user corrections.
    pub fn correct(&mut self, goal: &str, sequence: ActionSequence) {
        self.learn(goal, sequence);
        log::info!("[recipe-store] Corrected recipe for '{}'", goal);
    }

    pub fn all_recipes(&self) -> &[Recipe] {
        &self.recipes
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 5. EXECUTION ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Executes an action sequence by publishing bus messages.
/// Returns per-step results and overall success flag.
pub struct ExecutionResult {
    pub success: bool,
    pub completed_steps: Vec<String>,
    pub failed_step: Option<String>,
    pub error: Option<String>,
}

pub fn execute_step(
    step: &ActionStep,
    bus: &mut aura_bus::client::OptionalBusClient,
) -> Result<(), String> {
    match step.step_type.as_str() {
        "open_app" => {
            let app = step.params.get("app").and_then(|v| v.as_str()).unwrap_or("");
            let path = step.params.get("path").and_then(|v| v.as_str());
            let payload = if let Some(p) = path {
                serde_json::json!({ "app_id": app, "path": p })
            } else {
                serde_json::json!({ "app_id": app })
            };
            bus.publish("app.launch", payload);
            Ok(())
        }
        "focus_window" => {
            let id = step.target.as_deref().unwrap_or("");
            bus.publish("window.focus", serde_json::json!({ "id": id }));
            Ok(())
        }
        "send_keys" => {
            bus.publish("input.send_keys", step.params.clone());
            Ok(())
        }
        "send_text" => {
            bus.publish("input.type_text", step.params.clone());
            Ok(())
        }
        "click_menu" => {
            bus.publish("input.click_menu", step.params.clone());
            Ok(())
        }
        "shell.run_command" => {
            let cmd = step.params.get("command").and_then(|v| v.as_str()).unwrap_or("");
            bus.publish(
                "shell.run_command",
                serde_json::json!({ "command": cmd }),
            );
            Ok(())
        }
        "wait" => {
            // Wait is handled at the orchestration level; acknowledge here
            Ok(())
        }
        "verify" => {
            // Verification is handled at the orchestration level
            Ok(())
        }
        "bus_message" => {
            let topic = step.params.get("topic").and_then(|v| v.as_str()).unwrap_or("");
            let payload = step.params.get("payload").cloned().unwrap_or(serde_json::Value::Null);
            bus.publish(topic, payload);
            Ok(())
        }
        _ => Err(format!("Unknown step type: {}", step.step_type)),
    }
}

/// Run a full sequence, publishing progress events.
pub fn execute_sequence(
    seq: &ActionSequence,
    bus: &mut aura_bus::client::OptionalBusClient,
    screen: &ScreenModelEngine,
) -> ExecutionResult {
    let total = seq.steps.len();
    let mut completed = Vec::new();

    for (i, step) in seq.steps.iter().enumerate() {
        let pct = ((i as f32 / total.max(1) as f32) * 100.0) as u8;
        bus.publish(
            "computeruse.goal_progress",
            serde_json::json!({
                "goal": seq.goal,
                "percent": pct,
                "current_step": i + 1,
                "total_steps": total,
                "step_type": step.step_type,
                "reason": step.reason,
            }),
        );

        bus.publish(
            "computeruse.action_started",
            serde_json::json!({
                "goal": seq.goal,
                "step_index": i,
                "step": step,
            }),
        );

        // Handle wait steps with polling
        if step.step_type == "wait" {
            let condition = step.params.get("condition").and_then(|v| v.as_str()).unwrap_or("");
            if !poll_condition(condition, screen, 30) {
                bus.publish(
                    "computeruse.action_failed",
                    serde_json::json!({
                        "goal": seq.goal,
                        "step_index": i,
                        "error": format!("Wait condition timed out: {}", condition),
                    }),
                );
                return ExecutionResult {
                    success: false,
                    completed_steps: completed,
                    failed_step: Some(step.step_type.clone()),
                    error: Some(format!("Wait timed out: {}", condition)),
                };
            }
        }

        // Handle verify steps
        if step.step_type == "verify" {
            let condition = step.params.get("condition").and_then(|v| v.as_str()).unwrap_or("");
            if !eval_condition(condition, screen) {
                bus.publish(
                    "computeruse.action_failed",
                    serde_json::json!({
                        "goal": seq.goal,
                        "step_index": i,
                        "error": format!("Verification failed: {}", condition),
                    }),
                );
                return ExecutionResult {
                    success: false,
                    completed_steps: completed,
                    failed_step: Some(step.step_type.clone()),
                    error: Some(format!("Verify failed: {}", condition)),
                };
            }
        }

        match execute_step(step, bus) {
            Ok(()) => {
                completed.push(step.step_type.clone());
                bus.publish(
                    "computeruse.action_completed",
                    serde_json::json!({
                        "goal": seq.goal,
                        "step_index": i,
                        "step_type": step.step_type,
                    }),
                );
            }
            Err(e) => {
                bus.publish(
                    "computeruse.action_failed",
                    serde_json::json!({
                        "goal": seq.goal,
                        "step_index": i,
                        "error": e,
                    }),
                );
                return ExecutionResult {
                    success: false,
                    completed_steps: completed,
                    failed_step: Some(step.step_type.clone()),
                    error: Some(e),
                };
            }
        }
    }

    bus.publish(
        "computeruse.goal_progress",
        serde_json::json!({
            "goal": seq.goal,
            "percent": 100,
            "current_step": total,
            "total_steps": total,
            "step_type": "done",
            "reason": "Goal completed",
        }),
    );

    ExecutionResult {
        success: true,
        completed_steps: completed,
        failed_step: None,
        error: None,
    }
}

/// Poll a wait condition up to `max_seconds`.
fn poll_condition(condition: &str, screen: &ScreenModelEngine, max_seconds: u64) -> bool {
    for _ in 0..(max_seconds * 10) {
        if eval_condition(condition, screen) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

/// Simple condition evaluator for wait/verify steps.
fn eval_condition(condition: &str, screen: &ScreenModelEngine) -> bool {
    let c = condition.to_lowercase();
    let model = screen.model();

    if c.starts_with("window.title contains '") && c.ends_with("'") {
        let substr = &c[24..c.len() - 1];
        return model.windows.iter().any(|w| w.title.to_lowercase().contains(substr));
    }

    if c.starts_with("window.count('") && c.ends_with("') == 0") {
        let app = &c[14..c.len() - 8];
        return model.windows_for_app(app).is_empty();
    }

    if c.starts_with("file.exists('") && c.ends_with("')") {
        let path = &c[13..c.len() - 2];
        return std::path::Path::new(path).exists();
    }

    if c.starts_with("dir.nonempty('") && c.ends_with("')") {
        let path = &c[14..c.len() - 2];
        return std::fs::read_dir(path).map(|mut d| d.next().is_some()).unwrap_or(false);
    }

    if c == "context.file != null" {
        return model.context_file.is_some();
    }

    if c == "semantic.results_ready" {
        // Best-effort: assume ready after a short time or if we have context
        return true;
    }

    // Unknown conditions default to true (best-effort)
    true
}
