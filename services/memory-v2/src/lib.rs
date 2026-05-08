//! AuraOS Episodic Memory + Knowledge Graph
//!
//! Temporal reasoning, project detection, and semantic memory for AuraOS.
//! All data is local. Retention is configurable via AURA_MEMORY_RETENTION_DAYS.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Local, NaiveDate, TimeZone, Weekday};
use log;
use regex::Regex;
use serde::{Deserialize, Serialize};

// ─── Basic Types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EntityType {
    Person,
    Project,
    File,
    Concept,
    Command,
    App,
}

impl std::fmt::Display for EntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EntityType::Person => "person",
            EntityType::Project => "project",
            EntityType::File => "file",
            EntityType::Concept => "concept",
            EntityType::Command => "command",
            EntityType::App => "app",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for EntityType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "person" => Ok(EntityType::Person),
            "project" => Ok(EntityType::Project),
            "file" => Ok(EntityType::File),
            "concept" => Ok(EntityType::Concept),
            "command" => Ok(EntityType::Command),
            "app" => Ok(EntityType::App),
            _ => Err(format!("unknown entity type: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub entity_type: EntityType,
    pub metadata: HashMap<String, String>,
    pub first_seen: u64,
    pub last_seen: u64,
    pub occurrences: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub from: String,
    pub to: String,
    pub rel_type: String,
    pub strength: f32,
    pub first_seen: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub timestamp: u64,
    pub duration_secs: u64,
    pub episode_type: String,
    pub entities: Vec<String>,
    pub description: String,
    pub context: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: Option<String>,
    pub project_type: String,
    pub total_time_secs: u64,
    pub last_active: u64,
    pub key_files: Vec<String>,
    pub related_entities: Vec<String>,
}

// ─── Knowledge Graph ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeGraph {
    entities: HashMap<String, Entity>,
    relationships: Vec<Relationship>,
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            relationships: Vec::new(),
        }
    }

    pub fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn sanitize_id(name: &str) -> String {
        name.to_lowercase()
            .replace(' ', "_")
            .replace('/', "_")
            .replace('\\', "_")
            .replace('.', "_")
            .replace('-', "_")
    }

    pub fn get_or_create_entity(&mut self, name: &str, ty: EntityType) -> (String, bool) {
        let id = format!("{}:{}", ty, Self::sanitize_id(name));
        let now = Self::now();
        let is_new = if let Some(ent) = self.entities.get_mut(&id) {
            ent.last_seen = now;
            ent.occurrences = ent.occurrences.saturating_add(1);
            false
        } else {
            self.entities.insert(
                id.clone(),
                Entity {
                    id: id.clone(),
                    name: name.to_string(),
                    entity_type: ty,
                    metadata: HashMap::new(),
                    first_seen: now,
                    last_seen: now,
                    occurrences: 1,
                },
            );
            true
        };
        (id, is_new)
    }

    pub fn update_entity_metadata(&mut self, id: &str, key: &str, value: &str) {
        if let Some(ent) = self.entities.get_mut(id) {
            ent.metadata.insert(key.to_string(), value.to_string());
        }
    }

    pub fn get_entity(&self, id: &str) -> Option<&Entity> {
        self.entities.get(id)
    }

    pub fn find_entities_by_name(&self, name: &str) -> Vec<&Entity> {
        let name_lower = name.to_lowercase();
        self.entities
            .values()
            .filter(|e| e.name.to_lowercase().contains(&name_lower))
            .collect()
    }

    pub fn find_entities_by_type(&self, ty: EntityType) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|e| e.entity_type == ty)
            .collect()
    }

    pub fn add_relationship(&mut self, from: &str, to: &str, rel_type: &str) {
        let now = Self::now();
        if let Some(existing) = self
            .relationships
            .iter_mut()
            .find(|r| r.from == from && r.to == to && r.rel_type == rel_type)
        {
            existing.strength = (existing.strength + 0.1).min(1.0);
            return;
        }
        self.relationships.push(Relationship {
            from: from.to_string(),
            to: to.to_string(),
            rel_type: rel_type.to_string(),
            strength: 0.3,
            first_seen: now,
        });
    }

    pub fn get_relationships(&self, entity_id: &str) -> Vec<&Relationship> {
        self.relationships
            .iter()
            .filter(|r| r.from == entity_id || r.to == entity_id)
            .collect()
    }

    pub fn get_relationships_of_type(&self, entity_id: &str, rel_type: &str) -> Vec<&Relationship> {
        self.get_relationships(entity_id)
            .into_iter()
            .filter(|r| r.rel_type == rel_type)
            .collect()
    }

    pub fn all_entities(&self) -> &HashMap<String, Entity> {
        &self.entities
    }

    pub fn all_relationships(&self) -> &[Relationship] {
        &self.relationships
    }
}

// ─── Project Detector ─────────────────────────────────────────────────────────

pub struct ProjectDetector;

impl ProjectDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect_project(&self, file_path: &str) -> Option<Project> {
        let path = PathBuf::from(file_path);
        let mut current = path.parent()?.to_path_buf();

        // Walk up looking for project markers
        loop {
            let current_str = current.to_string_lossy().to_string();

            // Check for .git
            if current.join(".git").is_dir() {
                let name = current.file_name()?.to_string_lossy().to_string();
                let ptype = self.infer_project_type(&current_str);
                return Some(Project {
                    id: format!("project:{}", name),
                    name: name.clone(),
                    path: Some(current_str),
                    project_type: ptype,
                    total_time_secs: 0,
                    last_active: 0,
                    key_files: Vec::new(),
                    related_entities: Vec::new(),
                });
            }

            // Check for common project files
            let markers = [
                "Cargo.toml",
                "package.json",
                "pyproject.toml",
                "setup.py",
                "go.mod",
                "Makefile",
                "CMakeLists.txt",
                "build.gradle",
                "pom.xml",
            ];
            for marker in &markers {
                if current.join(marker).is_file() {
                    let name = current.file_name()?.to_string_lossy().to_string();
                    let ptype = self.infer_project_type(&current_str);
                    return Some(Project {
                        id: format!("project:{}", name),
                        name: name.clone(),
                        path: Some(current_str),
                        project_type: ptype,
                        total_time_secs: 0,
                        last_active: 0,
                        key_files: Vec::new(),
                        related_entities: Vec::new(),
                    });
                }
            }

            // Directory naming heuristics
            if let Some(parent) = current.parent() {
                let parent_name = parent.file_name()?.to_string_lossy().to_string();
                if parent_name == "work" || parent_name == "projects" {
                    let name = current.file_name()?.to_string_lossy().to_string();
                    let ptype = self.infer_project_type(&current_str);
                    return Some(Project {
                        id: format!("project:{}", name),
                        name: name.clone(),
                        path: Some(current_str),
                        project_type: ptype,
                        total_time_secs: 0,
                        last_active: 0,
                        key_files: Vec::new(),
                        related_entities: Vec::new(),
                    });
                }
            }

            if !current.pop() {
                break;
            }
        }
        None
    }

    fn infer_project_type(&self, path: &str) -> String {
        let p = Path::new(path);
        if p.join("Cargo.toml").exists() {
            return "rust".to_string();
        }
        if p.join("package.json").exists() {
            return "web".to_string();
        }
        if p.join("pyproject.toml").exists() || p.join("setup.py").exists() {
            return "python".to_string();
        }
        if p.join("go.mod").exists() {
            return "go".to_string();
        }
        // Try to infer from file path itself
        let path_lower = path.to_lowercase();
        if path_lower.ends_with(".rs") {
            return "rust".to_string();
        }
        if path_lower.ends_with(".py") {
            return "python".to_string();
        }
        if path_lower.ends_with(".js") || path_lower.ends_with(".ts") {
            return "web".to_string();
        }
        "unknown".to_string()
    }
}

// ─── Episodic Memory ──────────────────────────────────────────────────────────

pub struct EpisodicMemory {
    episodes: Vec<Episode>,
    episode_counter: u64,
}

impl EpisodicMemory {
    pub fn new() -> Self {
        Self {
            episodes: Vec::new(),
            episode_counter: 0,
        }
    }

    pub fn add_episode(&mut self, mut episode: Episode) -> String {
        self.episode_counter += 1;
        if episode.id.is_empty() {
            episode.id = format!("ep-{}-{}", episode.timestamp, self.episode_counter);
        }
        let id = episode.id.clone();
        self.episodes.push(episode);
        // Keep sorted by timestamp desc for easier queries
        self.episodes
            .sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        id
    }

    pub fn all_episodes(&self) -> &[Episode] {
        &self.episodes
    }

    pub fn filter<F>(&self, predicate: F) -> Vec<&Episode>
    where
        F: Fn(&&Episode) -> bool,
    {
        self.episodes.iter().filter(predicate).collect()
    }

    pub fn prune_before(&mut self, cutoff: u64) {
        self.episodes.retain(|e| e.timestamp >= cutoff);
    }
}

// ─── Temporal Engine ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum TimeQuery {
    Range(u64, u64),   // start, end (inclusive start, exclusive end)
    Before(u64),       // before timestamp
    After(u64),        // after timestamp
    Around(u64, u64),  // center, radius_secs
    All,
}

pub struct TemporalEngine;

impl TemporalEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(query: &str) -> Option<TimeQuery> {
        let q = query.to_lowercase();
        let now = Local::now();
        let _today = now.date_naive();

        // "between X and Y"
        if let Some(rest) = q.strip_prefix("between ") {
            if let Some((a, b)) = rest.split_once(" and ") {
                let t1 = Self::parse_time_phrase(a.trim())?;
                let t2 = Self::parse_time_phrase(b.trim())?;
                return Some(TimeQuery::Range(t1, t2));
            }
        }

        // "before X"
        if let Some(rest) = q.strip_prefix("before ") {
            let ts = Self::parse_time_phrase(rest.trim())?;
            return Some(TimeQuery::Before(ts));
        }

        // "after Y"
        if let Some(rest) = q.strip_prefix("after ") {
            let ts = Self::parse_time_phrase(rest.trim())?;
            return Some(TimeQuery::After(ts));
        }

        // Try to find time phrases anywhere in the query
        // Common patterns: "yesterday", "last week", "tuesday", "3pm", "morning"
        for phrase in q.split(|c: char| c == '?' || c == '.' || c == ',') {
            let phrase = phrase.trim();
            if let Some(tq) = Self::parse_time_phrase_as_query(phrase) {
                return Some(tq);
            }
        }

        None
    }

    fn parse_time_phrase_as_query(phrase: &str) -> Option<TimeQuery> {
        let phrase = phrase.trim();
        if phrase.is_empty() {
            return None;
        }

        // Direct day-of-week or time-of-day words
        let now = Local::now();
        let today = now.date_naive();

        // Yesterday
        if phrase == "yesterday" {
            let yesterday = today.pred_opt()?;
            let start = yesterday.and_hms_opt(0, 0, 0)?;
            let end = today.and_hms_opt(0, 0, 0)?;
            let start_dt = Local.from_local_datetime(&start).single()?;
            let end_dt = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(start_dt.timestamp() as u64, end_dt.timestamp() as u64));
        }

        // Today
        if phrase == "today" {
            let start = today.and_hms_opt(0, 0, 0)?;
            let start_dt = Local.from_local_datetime(&start).single()?;
            return Some(TimeQuery::After(start_dt.timestamp() as u64));
        }

        // Last week
        if phrase == "last week" {
            let ts = (now.timestamp() - 7 * 24 * 60 * 60) as u64;
            return Some(TimeQuery::After(ts));
        }

        // This week
        if phrase == "this week" {
            let weekday = now.weekday().num_days_from_monday() as i64;
            let week_start = today - chrono::Duration::days(weekday);
            let start = week_start.and_hms_opt(0, 0, 0)?;
            let start_dt = Local.from_local_datetime(&start).single()?;
            return Some(TimeQuery::After(start_dt.timestamp() as u64));
        }

        // Last month
        if phrase == "last month" {
            let ts = (now.timestamp() - 30 * 24 * 60 * 60) as u64;
            return Some(TimeQuery::After(ts));
        }

        // This month
        if phrase == "this month" {
            let start = NaiveDate::from_ymd_opt(now.year(), now.month(), 1)?;
            let start = start.and_hms_opt(0, 0, 0)?;
            let start_dt = Local.from_local_datetime(&start).single()?;
            return Some(TimeQuery::After(start_dt.timestamp() as u64));
        }

        // Morning / afternoon / evening
        if phrase == "morning" {
            let start = today.and_hms_opt(6, 0, 0)?;
            let end = today.and_hms_opt(12, 0, 0)?;
            let s = Local.from_local_datetime(&start).single()?;
            let e = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(s.timestamp() as u64, e.timestamp() as u64));
        }
        if phrase == "afternoon" {
            let start = today.and_hms_opt(12, 0, 0)?;
            let end = today.and_hms_opt(18, 0, 0)?;
            let s = Local.from_local_datetime(&start).single()?;
            let e = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(s.timestamp() as u64, e.timestamp() as u64));
        }
        if phrase == "evening" {
            let start = today.and_hms_opt(18, 0, 0)?;
            let end = today.and_hms_opt(22, 0, 0)?;
            let s = Local.from_local_datetime(&start).single()?;
            let e = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(s.timestamp() as u64, e.timestamp() as u64));
        }

        // Day of week
        if let Some(wd) = Self::parse_weekday(phrase) {
            let today_wd = now.weekday();
            let days_back = (today_wd.num_days_from_monday() + 7 - wd.num_days_from_monday()) % 7;
            let target = if days_back == 0 {
                today // today is that day
            } else {
                today - chrono::Duration::days(days_back as i64)
            };
            let start = target.and_hms_opt(0, 0, 0)?;
            let end = (target + chrono::Duration::days(1)).and_hms_opt(0, 0, 0)?;
            let s = Local.from_local_datetime(&start).single()?;
            let e = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(s.timestamp() as u64, e.timestamp() as u64));
        }

        // Time like "3pm", "15:00"
        if let Some(hour) = Self::parse_hour(phrase) {
            let start = today.and_hms_opt(hour, 0, 0)?;
            let end = today.and_hms_opt(hour.saturating_add(1), 0, 0)?;
            let s = Local.from_local_datetime(&start).single()?;
            let e = Local.from_local_datetime(&end).single()?;
            return Some(TimeQuery::Range(s.timestamp() as u64, e.timestamp() as u64));
        }

        None
    }

    fn parse_time_phrase(phrase: &str) -> Option<u64> {
        // Used for before/after/between
        if let Some(tq) = Self::parse_time_phrase_as_query(phrase) {
            match tq {
                TimeQuery::Range(start, _) => Some(start),
                TimeQuery::After(ts) => Some(ts),
                TimeQuery::Before(ts) => Some(ts),
                TimeQuery::Around(center, _) => Some(center),
                TimeQuery::All => None,
            }
        } else {
            None
        }
    }

    fn parse_weekday(s: &str) -> Option<Weekday> {
        match s {
            "monday" | "mon" => Some(Weekday::Mon),
            "tuesday" | "tue" | "tues" => Some(Weekday::Tue),
            "wednesday" | "wed" => Some(Weekday::Wed),
            "thursday" | "thu" | "thurs" => Some(Weekday::Thu),
            "friday" | "fri" => Some(Weekday::Fri),
            "saturday" | "sat" => Some(Weekday::Sat),
            "sunday" | "sun" => Some(Weekday::Sun),
            _ => None,
        }
    }

    fn parse_hour(s: &str) -> Option<u32> {
        let s = s.trim();
        // "3pm", "3:00pm", "15:00"
        let re = Regex::new(r"^(\d{1,2})(?::(\d{2}))?\s*(am|pm)?$").ok()?;
        let caps = re.captures(s)?;
        let hour: u32 = caps.get(1)?.as_str().parse().ok()?;
        let period = caps.get(3).map(|m| m.as_str());
        match period {
            Some("am") => {
                if hour == 12 {
                    Some(0)
                } else {
                    Some(hour)
                }
            }
            Some("pm") => {
                if hour == 12 {
                    Some(12)
                } else {
                    Some(hour + 12)
                }
            }
            _ => {
                if hour <= 23 {
                    Some(hour)
                } else {
                    None
                }
            }
        }
    }

    pub fn filter_episodes<'a>(&self, episodes: &'a [Episode], query: &TimeQuery) -> Vec<&'a Episode> {
        episodes
            .iter()
            .filter(|e| match query {
                TimeQuery::Range(start, end) => {
                    e.timestamp >= *start && e.timestamp < *end
                }
                TimeQuery::Before(ts) => e.timestamp < *ts,
                TimeQuery::After(ts) => e.timestamp >= *ts,
                TimeQuery::Around(center, radius) => {
                    let start = center.saturating_sub(*radius);
                    let end = center.saturating_add(*radius);
                    e.timestamp >= start && e.timestamp <= end
                }
                TimeQuery::All => true,
            })
            .collect()
    }
}

// ─── Memory Service ───────────────────────────────────────────────────────────

pub struct MemoryService {
    pub graph: KnowledgeGraph,
    pub episodes: EpisodicMemory,
    pub projects: HashMap<String, Project>,

    // Transient state for episode generation
    current_app: Option<(String, u64)>, // (app_entity_id, focus_start)
    file_events: Vec<(String, u64)>,    // (file_entity_id, timestamp)
    last_command_id: Option<String>,
    user_id: String,
    last_tick: u64,
    episode_counter: u64,
    data_dir: PathBuf,

    // Discovery queue for bus publishing
    pub discoveries: Vec<(String, String, String)>, // (entity_type, name, id)
    pub project_detections: Vec<Project>,
}

impl MemoryService {
    pub fn new() -> Self {
        let data_dir = Self::data_dir();
        std::fs::create_dir_all(&data_dir).ok();

        let mut service = Self {
            graph: KnowledgeGraph::new(),
            episodes: EpisodicMemory::new(),
            projects: HashMap::new(),
            current_app: None,
            file_events: Vec::new(),
            last_command_id: None,
            user_id: "user:me".to_string(),
            last_tick: 0,
            episode_counter: 0,
            data_dir,
            discoveries: Vec::new(),
            project_detections: Vec::new(),
        };

        service.load();
        service
    }

    fn data_dir() -> PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".local/share/auraos/memory-v2")
        } else {
            PathBuf::from("/tmp/auraos-memory-v2")
        }
    }

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn next_episode_id(&mut self, timestamp: u64) -> String {
        self.episode_counter += 1;
        format!("ep-{}-{}", timestamp, self.episode_counter)
    }

    // ── Event Processing ─────────────────────────────────────────────────────

    pub fn process_context_changed(&mut self, payload: &serde_json::Value) {
        let app = payload
            .get("active_app")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let now = Self::now();

        if !app.is_empty() {
            let (app_id, app_new) = self.graph.get_or_create_entity(app, EntityType::App);
            if app_new {
                self.discoveries.push(("app".to_string(), app.to_string(), app_id.clone()));
            }

            // Check if app changed
            let app_changed = match &self.current_app {
                Some((prev_id, _)) => prev_id != &app_id,
                None => true,
            };

            if app_changed {
                // End previous focus session if applicable
                if let Some((prev_app_id, start)) = self.current_app.take() {
                    let duration = now.saturating_sub(start);
                    if duration >= 600 {
                        // > 10 minutes
                        let app_name = self
                            .graph
                            .get_entity(&prev_app_id)
                            .map(|e| e.name.clone())
                            .unwrap_or_else(|| prev_app_id.clone());
                        let desc = format!("Focused on {} for {} min", app_name, duration / 60);
                        let ep = Episode {
                            id: self.next_episode_id(start),
                            timestamp: start,
                            duration_secs: duration,
                            episode_type: "focus_session".to_string(),
                            entities: vec![prev_app_id.clone(), self.user_id.clone()],
                            description: desc,
                            context: {
                                let mut m = HashMap::new();
                                m.insert("app".to_string(), app_name);
                                m
                            },
                        };
                        self.episodes.add_episode(ep);
                    }
                }

                self.current_app = Some((app_id.clone(), now));
                self.graph
                    .add_relationship(&self.user_id, &app_id, "uses");
            }
        }

        // Process recent files from context
        if let Some(files) = payload.get("recent_files").and_then(|v| v.as_array()) {
            for f in files {
                if let Some(path) = f.as_str() {
                    let (file_id, file_new) = self.graph.get_or_create_entity(path, EntityType::File);
                    if file_new {
                        self.discoveries.push(("file".to_string(), path.to_string(), file_id.clone()));
                    }
                    self.file_events.push((file_id, now));
                }
            }
        }
    }

    pub fn process_file_opened(&mut self, payload: &serde_json::Value) {
        let path = payload.get("path").and_then(|v| v.as_str()).unwrap_or("");
        if path.is_empty() {
            return;
        }
        let now = Self::now();

        let (file_id, file_new) = self.graph.get_or_create_entity(path, EntityType::File);
        if file_new {
            self.discoveries.push(("file".to_string(), path.to_string(), file_id.clone()));
        }
        self.file_events.push((file_id.clone(), now));

        // Link to project
        let detector = ProjectDetector::new();
        if let Some(project) = detector.detect_project(path) {
            let (proj_id, proj_new) = self
                .graph
                .get_or_create_entity(&project.name, EntityType::Project);
            if proj_new {
                self.discoveries.push(("project".to_string(), project.name.clone(), proj_id.clone()));
                self.project_detections.push(project.clone());
            }
            self.graph
                .update_entity_metadata(&proj_id, "path", project.path.as_deref().unwrap_or(""));
            self.graph
                .update_entity_metadata(&proj_id, "project_type", &project.project_type);
            self.graph.add_relationship(&proj_id, &file_id, "contains");
            self.graph
                .add_relationship(&self.user_id, &proj_id, "works_on");

            let mut proj_entry = project;
            proj_entry.last_active = now;
            if let Some(existing) = self.projects.get_mut(&proj_entry.id) {
                existing.last_active = now;
            } else {
                self.projects.insert(proj_entry.id.clone(), proj_entry);
            }
        }
    }

    pub fn process_command_executed(&mut self, payload: &serde_json::Value) {
        let cmd = payload
            .get("command")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if cmd.is_empty() {
            return;
        }
        let now = Self::now();

        let (cmd_id, cmd_new) = self.graph.get_or_create_entity(cmd, EntityType::Command);
        if cmd_new {
            self.discoveries.push(("command".to_string(), cmd.to_string(), cmd_id.clone()));
        }

        // Link to previous command
        if let Some(ref prev) = self.last_command_id {
            self.graph.add_relationship(prev, &cmd_id, "precedes");
        }
        self.last_command_id = Some(cmd_id.clone());

        // Extract file paths from command
        let re = Regex::new(r"[\w/\\~.-]+\.\w+").unwrap_or_else(|_| Regex::new(r".").unwrap());
        let mut linked_files = Vec::new();
        for mat in re.find_iter(cmd) {
            let path = mat.as_str();
            if path.contains('/') || path.contains('\\') || path.contains('.') {
                let (file_id, file_new) = self.graph.get_or_create_entity(path, EntityType::File);
                if file_new {
                    self.discoveries.push(("file".to_string(), path.to_string(), file_id.clone()));
                }
                self.graph.add_relationship(&cmd_id, &file_id, "mentions");
                linked_files.push(file_id);
            }
        }

        // Create a lightweight episode for significant commands
        if cmd.len() > 3 && !cmd.starts_with("ls") && !cmd.starts_with("cd") && !cmd.starts_with("pwd") {
            let desc = format!("Ran command: {}", cmd);
            let mut entities = vec![cmd_id.clone(), self.user_id.clone()];
            entities.extend(linked_files);
            let ep = Episode {
                id: self.next_episode_id(now),
                timestamp: now,
                duration_secs: 0,
                episode_type: "command".to_string(),
                entities,
                description: desc,
                context: {
                    let mut m = HashMap::new();
                    m.insert("command".to_string(), cmd.to_string());
                    m
                },
            };
            self.episodes.add_episode(ep);
        }
    }

    pub fn process_file_tagged(&mut self, payload: &serde_json::Value) {
        let path = payload.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let tags = payload
            .get("tags")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.as_str().map(|s| s.to_string()))
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();

        if path.is_empty() || tags.is_empty() {
            return;
        }

        let (file_id, file_new) = self.graph.get_or_create_entity(path, EntityType::File);
        if file_new {
            self.discoveries.push(("file".to_string(), path.to_string(), file_id.clone()));
        }
        for tag in &tags {
            let (concept_id, concept_new) = self.graph.get_or_create_entity(tag, EntityType::Concept);
            if concept_new {
                self.discoveries.push(("concept".to_string(), tag.to_string(), concept_id.clone()));
            }
            self.graph.add_relationship(&file_id, &concept_id, "mentions");
        }
    }

    pub fn process_device_appeared(&mut self, payload: &serde_json::Value) {
        let name = payload
            .get("device_name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !name.is_empty() {
            let (person_id, person_new) = self.graph.get_or_create_entity(name, EntityType::Person);
            if person_new {
                self.discoveries.push(("person".to_string(), name.to_string(), person_id));
            }
        }
    }

    pub fn process_session_changed(&mut self, payload: &serde_json::Value) {
        let session = payload
            .get("session")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let now = Self::now();
        if !session.is_empty() {
            let desc = format!("Session changed to {}", session);
            let ep = Episode {
                id: self.next_episode_id(now),
                timestamp: now,
                duration_secs: 0,
                episode_type: "session_change".to_string(),
                entities: vec![self.user_id.clone()],
                description: desc,
                context: {
                    let mut m = HashMap::new();
                    m.insert("session".to_string(), session.to_string());
                    m
                },
            };
            self.episodes.add_episode(ep);
        }
    }

    pub fn process_project_detected(&mut self, payload: &serde_json::Value) {
        let name = payload
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let path = payload.get("path").and_then(|v| v.as_str());
        let ptype = payload
            .get("project_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        if !name.is_empty() {
            let (proj_id, proj_new) = self.graph.get_or_create_entity(name, EntityType::Project);
            if proj_new {
                self.discoveries.push(("project".to_string(), name.to_string(), proj_id.clone()));
                self.project_detections.push(Project {
                    id: proj_id.clone(),
                    name: name.to_string(),
                    path: path.map(|s| s.to_string()),
                    project_type: ptype.to_string(),
                    total_time_secs: 0,
                    last_active: Self::now(),
                    key_files: Vec::new(),
                    related_entities: Vec::new(),
                });
            }
            if let Some(p) = path {
                self.graph.update_entity_metadata(&proj_id, "path", p);
            }
            self.graph.update_entity_metadata(&proj_id, "project_type", ptype);

            let project = Project {
                id: proj_id.clone(),
                name: name.to_string(),
                path: path.map(|s| s.to_string()),
                project_type: ptype.to_string(),
                total_time_secs: 0,
                last_active: Self::now(),
                key_files: Vec::new(),
                related_entities: Vec::new(),
            };
            self.projects.entry(proj_id.clone()).or_insert(project);
        }
    }

    // ── Periodic Tick ────────────────────────────────────────────────────────

    pub fn tick(&mut self) {
        let now = Self::now();
        self.last_tick = now;

        self.generate_file_editing_episodes(now);
        self.generate_project_episodes(now);
        self.prune_old_events(now);
    }

    fn generate_file_editing_episodes(&mut self, _now: u64) {
        // Group file events by file_id
        let mut by_file: HashMap<String, Vec<u64>> = HashMap::new();
        for (file_id, ts) in &self.file_events {
            by_file.entry(file_id.clone()).or_default().push(*ts);
        }

        let mut processed = HashSet::new();
        for (file_id, timestamps) in &by_file {
            if timestamps.len() >= 2 {
                // Check if events are clustered within 30 min
                let min_ts = *timestamps.iter().min().unwrap_or(&0);
                let max_ts = *timestamps.iter().max().unwrap_or(&0);
                if max_ts.saturating_sub(min_ts) <= 1800 {
                    let duration = max_ts.saturating_sub(min_ts);
                    let file_name = self
                        .graph
                        .get_entity(file_id)
                        .map(|e| e.name.clone())
                        .unwrap_or_else(|| file_id.clone());
                    let desc = format!(
                        "Edited {} for {} min",
                        file_name,
                        (duration / 60).max(1)
                    );
                    let ep = Episode {
                        id: self.next_episode_id(min_ts),
                        timestamp: min_ts,
                        duration_secs: duration,
                        episode_type: "file_editing".to_string(),
                        entities: vec![file_id.clone(), self.user_id.clone()],
                        description: desc,
                        context: {
                            let mut m = HashMap::new();
                            m.insert("file".to_string(), file_name);
                            m
                        },
                    };
                    self.episodes.add_episode(ep);
                    processed.insert(file_id.clone());
                }
            }
        }

        self.file_events.retain(|(fid, _)| !processed.contains(fid));
    }

    fn generate_project_episodes(&mut self, now: u64) {
        // Find files accessed in the last 30 minutes that belong to the same project
        let window = 1800u64;
        let recent_files: Vec<(String, u64)> = self
            .file_events
            .iter()
            .filter(|(_, ts)| now.saturating_sub(*ts) <= window)
            .cloned()
            .collect();

        let mut project_files: HashMap<String, Vec<(String, u64)>> = HashMap::new();
        for (file_id, ts) in &recent_files {
            if let Some(proj_rel) = self
                .graph
                .get_relationships(file_id)
                .into_iter()
                .find(|r| r.rel_type == "contains")
            {
                project_files
                    .entry(proj_rel.from.clone())
                    .or_default()
                    .push((file_id.clone(), *ts));
            }
        }

        for (proj_id, files) in &project_files {
            if files.len() >= 2 {
                let min_ts = files.iter().map(|(_, ts)| *ts).min().unwrap_or(0);
                let max_ts = files.iter().map(|(_, ts)| *ts).max().unwrap_or(0);
                let duration = max_ts.saturating_sub(min_ts);
                let proj_name = self
                    .graph
                    .get_entity(proj_id)
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| proj_id.clone());
                let file_names: Vec<String> = files
                    .iter()
                    .map(|(fid, _)| {
                        self.graph
                            .get_entity(fid)
                            .map(|e| e.name.clone())
                            .unwrap_or_else(|| fid.clone())
                    })
                    .collect();
                let desc = format!(
                    "Worked on {} ({} files: {})",
                    proj_name,
                    file_names.len(),
                    file_names.join(", ")
                );
                let mut entities = vec![proj_id.clone(), self.user_id.clone()];
                entities.extend(files.iter().map(|(fid, _)| fid.clone()));
                let ep = Episode {
                    id: self.next_episode_id(min_ts),
                    timestamp: min_ts,
                    duration_secs: duration,
                    episode_type: "project_work".to_string(),
                    entities,
                    description: desc,
                    context: {
                        let mut m = HashMap::new();
                        m.insert("project".to_string(), proj_name);
                        m
                    },
                };
                self.episodes.add_episode(ep);

                // Update project stats
                if let Some(proj) = self.projects.get_mut(proj_id) {
                    proj.total_time_secs += duration.max(60);
                    proj.last_active = now;
                    for (fid, _) in files {
                        if !proj.key_files.contains(fid) {
                            proj.key_files.push(fid.clone());
                        }
                        if !proj.related_entities.contains(fid) {
                            proj.related_entities.push(fid.clone());
                        }
                    }
                }
            }
        }
    }

    fn prune_old_events(&mut self, now: u64) {
        let cutoff = now.saturating_sub(3600); // 1 hour
        self.file_events.retain(|(_, ts)| *ts > cutoff);
    }

    // ── Queries ──────────────────────────────────────────────────────────────

    pub fn query_entities(&self, name_filter: Option<&str>, ty_filter: Option<EntityType>) -> Vec<&Entity> {
        self.graph
            .all_entities()
            .values()
            .filter(|e| {
                let name_ok = name_filter.map_or(true, |f| e.name.to_lowercase().contains(f));
                let ty_ok = ty_filter.as_ref().map_or(true, |t| e.entity_type == *t);
                name_ok && ty_ok
            })
            .collect()
    }

    pub fn query_relationships(&self, entity_id: Option<&str>, rel_type: Option<&str>) -> Vec<&Relationship> {
        self.graph
            .all_relationships()
            .iter()
            .filter(|r| {
                let entity_ok = entity_id.map_or(true, |id| r.from == id || r.to == id);
                let type_ok = rel_type.map_or(true, |t| r.rel_type == t);
                entity_ok && type_ok
            })
            .collect()
    }

    pub fn query_timeline(&self, start: u64, end: u64, ep_type: Option<&str>) -> Vec<&Episode> {
        self.episodes
            .filter(|e| {
                let time_ok = e.timestamp >= start && e.timestamp <= end;
                let type_ok = ep_type.map_or(true, |t| e.episode_type == t);
                time_ok && type_ok
            })
    }

    pub fn query_projects(&self) -> Vec<&Project> {
        self.projects.values().collect()
    }

    pub fn query_episodes(&self, query: &str) -> Vec<&Episode> {
        let q_lower = query.to_lowercase();

        // Try to extract time query
        let time_query = TemporalEngine::parse(&q_lower);

        // Try to extract episode type
        let ep_type = Self::extract_episode_type(&q_lower);

        // Try to find entity names in the query
        let entity_ids = self.find_entity_ids_in_query(&q_lower);

        let mut results: Vec<&Episode> = self.episodes.all_episodes().iter().collect();

        // Apply time filter
        if let Some(ref tq) = time_query {
            results.retain(|e| match tq {
                TimeQuery::Range(start, end) => e.timestamp >= *start && e.timestamp < *end,
                TimeQuery::Before(ts) => e.timestamp < *ts,
                TimeQuery::After(ts) => e.timestamp >= *ts,
                TimeQuery::Around(center, radius) => {
                    let s = center.saturating_sub(*radius);
                    let en = center.saturating_add(*radius);
                    e.timestamp >= s && e.timestamp <= en
                }
                TimeQuery::All => true,
            });
        }

        // Apply type filter
        if let Some(ref et) = ep_type {
            results.retain(|e| &e.episode_type == et);
        }

        // Apply entity filter if any entities were recognized
        if !entity_ids.is_empty() {
            results.retain(|e| e.entities.iter().any(|ent_id| entity_ids.contains(ent_id)));
        }

        // If we have a "before X" where X is a concept, resolve it
        if q_lower.contains("before ") {
            if let Some(concept) = Self::extract_concept_after(&q_lower, "before ") {
                if let Some(target_ts) = self.find_concept_timestamp(&concept) {
                    results.retain(|e| e.timestamp < target_ts);
                }
            }
        }

        results
    }

    pub fn ask(&self, query: &str) -> serde_json::Value {
        let q_lower = query.to_lowercase();

        // "when did I last work on X?" -> most recent episode with X
        if q_lower.contains("when did i last") || q_lower.contains("last time") {
            let concept = Self::extract_target_concept(&q_lower);
            if let Some(concept) = concept {
                let entity_ids = self.find_entity_ids_in_query(&concept);
                let mut matches: Vec<&Episode> = self
                    .episodes
                    .all_episodes()
                    .iter()
                    .filter(|e| entity_ids.iter().any(|id| e.entities.contains(id)))
                    .collect();
                matches.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
                if let Some(ep) = matches.first() {
                    return serde_json::json!({
                        "answer": ep.description,
                        "episode": ep,
                    });
                }
            }
        }

        // Default: return matching episodes
        let episodes = self.query_episodes(query);
        serde_json::json!({
            "episodes": episodes,
            "entities": self.find_entity_ids_in_query(&q_lower),
        })
    }

    fn extract_episode_type(q: &str) -> Option<String> {
        if q.contains("focus session") || q.contains("focus") {
            Some("focus_session".to_string())
        } else if q.contains("file editing") || q.contains("edited") {
            Some("file_editing".to_string())
        } else if q.contains("project work") || q.contains("worked on") {
            Some("project_work".to_string())
        } else if q.contains("command") || q.contains("ran") {
            Some("command".to_string())
        } else {
            None
        }
    }

    fn find_entity_ids_in_query(&self, q: &str) -> Vec<String> {
        let mut ids = Vec::new();
        for ent in self.graph.all_entities().values() {
            if q.contains(&ent.name.to_lowercase()) {
                ids.push(ent.id.clone());
            }
        }
        ids
    }

    fn extract_concept_after(q: &str, prefix: &str) -> Option<String> {
        let rest = q.strip_prefix(prefix)?;
        // Take the next few words as concept
        let concept = rest.split(|c: char| c == '?' || c == '.')
            .next()?
            .trim()
            .to_string();
        if concept.is_empty() {
            None
        } else {
            Some(concept)
        }
    }

    fn extract_target_concept(q: &str) -> Option<String> {
        // "when did I last work on the billing module?"
        let patterns = [
            "work on ",
            "worked on ",
            "look at ",
            "looked at ",
            "do ",
            "did ",
        ];
        for pat in &patterns {
            if let Some(pos) = q.find(pat) {
                let rest = &q[pos + pat.len()..];
                let concept = rest.split(|c: char| c == '?' || c == '.').next()?.trim();
                if !concept.is_empty() {
                    return Some(concept.to_string());
                }
            }
        }
        None
    }

    fn find_concept_timestamp(&self, concept: &str) -> Option<u64> {
        let concept_lower = concept.to_lowercase();
        let entity_ids: Vec<String> = self
            .graph
            .all_entities()
            .values()
            .filter(|e| e.name.to_lowercase().contains(&concept_lower))
            .map(|e| e.id.clone())
            .collect();

        self.episodes
            .all_episodes()
            .iter()
            .filter(|e| entity_ids.iter().any(|id| e.entities.contains(id)))
            .map(|e| e.timestamp)
            .min()
    }

    // ── Insights ─────────────────────────────────────────────────────────────

    pub fn drain_discoveries(&mut self) -> Vec<(String, String, String)> {
        std::mem::take(&mut self.discoveries)
    }

    pub fn drain_project_detections(&mut self) -> Vec<Project> {
        std::mem::take(&mut self.project_detections)
    }

    pub fn generate_insights(&self) -> Vec<String> {
        let mut insights = Vec::new();
        let now = Self::now();

        for proj in self.projects.values() {
            let days_inactive = (now.saturating_sub(proj.last_active)) / 86400;
            if days_inactive >= 5 && days_inactive <= 30 {
                insights.push(format!(
                    "You haven't worked on {} in {} days",
                    proj.name, days_inactive
                ));
            }
        }

        insights
    }

    // ── Persistence ──────────────────────────────────────────────────────────

    pub fn load(&mut self) {
        let graph_path = self.data_dir.join("graph.json");
        let episodes_path = self.data_dir.join("episodes.jsonl");

        if graph_path.exists() {
            if let Ok(content) = fs::read_to_string(&graph_path) {
                if let Ok(graph) = serde_json::from_str::<KnowledgeGraph>(&content) {
                    self.graph = graph;
                    log::info!("[memory-v2] Loaded graph with {} entities", self.graph.all_entities().len());
                }
            }
        }

        if episodes_path.exists() {
            let file = match fs::File::open(&episodes_path) {
                Ok(f) => f,
                Err(_) => return,
            };
            let reader = BufReader::new(file);
            let cutoff = self.retention_cutoff();
            for line in reader.lines() {
                if let Ok(line) = line {
                    if let Ok(ep) = serde_json::from_str::<Episode>(&line) {
                        if ep.timestamp >= cutoff {
                            self.episodes.add_episode(ep);
                        }
                    }
                }
            }
            log::info!(
                "[memory-v2] Loaded {} episodes",
                self.episodes.all_episodes().len()
            );
        }

        // Also try to load projects from graph entities
        for ent in self.graph.find_entities_by_type(EntityType::Project) {
            let path = ent.metadata.get("path").cloned();
            let ptype = ent.metadata.get("project_type").cloned().unwrap_or_else(|| "unknown".to_string());
            let project = Project {
                id: ent.id.clone(),
                name: ent.name.clone(),
                path,
                project_type: ptype,
                total_time_secs: 0,
                last_active: ent.last_seen,
                key_files: Vec::new(),
                related_entities: Vec::new(),
            };
            self.projects.entry(ent.id.clone()).or_insert(project);
        }
    }

    pub fn save(&self) {
        let graph_path = self.data_dir.join("graph.json");
        let episodes_path = self.data_dir.join("episodes.jsonl");

        if let Ok(json) = serde_json::to_string_pretty(&self.graph) {
            if let Err(e) = fs::write(&graph_path, json) {
                log::warn!("[memory-v2] Failed to save graph: {}", e);
            }
        }

        let cutoff = self.retention_cutoff();
        if let Ok(file) = fs::File::create(&episodes_path) {
            let mut writer = std::io::BufWriter::new(file);
            for ep in self.episodes.all_episodes() {
                if ep.timestamp >= cutoff {
                    if let Ok(line) = serde_json::to_string(ep) {
                        if writeln!(writer, "{}", line).is_err() {
                            log::warn!("[memory-v2] Failed to write episode");
                        }
                    }
                }
            }
        }
    }

    fn retention_cutoff(&self) -> u64 {
        let days: u64 = std::env::var("AURA_MEMORY_RETENTION_DAYS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(90);
        let now = Self::now();
        now.saturating_sub(days * 86400)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub entity_count: usize,
    pub relationship_count: usize,
    pub episode_count: usize,
    pub project_count: usize,
}
