//! AuraOS Semantic File System
//!
//! Content indexing, natural language search, auto-tagging,
//! and lightweight knowledge graph for the AuraOS ecosystem.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, RwLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Local, NaiveDate, TimeZone};
use log;
use regex::Regex;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

// ─── Data Types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub content_type: String,
    pub size: u64,
    pub modified: u64,
    pub tags: Vec<String>,
    pub content_preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entry: FileEntry,
    pub score: f32,
    pub matched_terms: Vec<String>,
}

// ─── FileIndex ────────────────────────────────────────────────────────────────

pub struct FileIndex {
    entries: HashMap<PathBuf, FileEntry>,
    last_scan: Option<Instant>,
    scan_paths: Vec<PathBuf>,
}

impl FileIndex {
    pub fn new() -> Self {
        let paths = Self::resolve_index_paths();
        Self {
            entries: HashMap::new(),
            last_scan: None,
            scan_paths: paths,
        }
    }

    pub fn resolve_index_paths() -> Vec<PathBuf> {
        if let Ok(env_paths) = std::env::var("AURA_SEMANTIC_INDEX_PATHS") {
            env_paths.split(':').map(PathBuf::from).collect()
        } else if let Ok(home) = std::env::var("HOME") {
            vec![PathBuf::from(home)]
        } else {
            vec![PathBuf::from("/")]
        }
    }

    pub fn scan(&mut self) {
        let mut new_entries = HashMap::new();
        for root in &self.scan_paths {
            if !root.exists() {
                log::warn!("[semantic-fs] Scan path does not exist: {:?}", root);
                continue;
            }
            let gitignore = load_gitignore(root);
            for result in WalkDir::new(root).follow_links(false) {
                let Ok(entry) = result else { continue };
                let path = entry.path();
                if !entry.file_type().is_file() {
                    continue;
                }
                if is_ignored(path, &gitignore) {
                    continue;
                }
                // Check parent .gitignore if deeper
                if let Some(parent) = path.parent() {
                    if parent != root {
                        let parent_gitignore = load_gitignore(parent);
                        if is_ignored(path, &parent_gitignore) {
                            continue;
                        }
                    }
                }
                if let Some(file_entry) = build_file_entry(path) {
                    new_entries.insert(path.to_path_buf(), file_entry);
                }
            }
        }
        self.entries = new_entries;
        self.last_scan = Some(Instant::now());
        log::info!("[semantic-fs] Indexed {} files", self.entries.len());
    }

    pub fn entries(&self) -> &HashMap<PathBuf, FileEntry> {
        &self.entries
    }

    pub fn get(&self, path: &Path) -> Option<&FileEntry> {
        self.entries.get(path)
    }

    pub fn file_count(&self) -> usize {
        self.entries.len()
    }

    pub fn last_scan_time(&self) -> Option<u64> {
        self.last_scan.map(|i| {
            let elapsed = i.elapsed().as_secs();
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            now.saturating_sub(elapsed)
        })
    }
}

fn load_gitignore(dir: &Path) -> Vec<String> {
    let path = dir.join(".gitignore");
    let Ok(file) = fs::File::open(path) else {
        return vec![];
    };
    let reader = BufReader::new(file);
    reader
        .lines()
        .filter_map(|l| l.ok())
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

fn is_ignored(path: &Path, patterns: &[String]) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    for pattern in patterns {
        let pat = pattern.trim();
        if pat.is_empty() {
            continue;
        }
        if pat.ends_with('/') {
            let dir_name = pat.trim_end_matches('/');
            if path.components().any(|c| c.as_os_str() == dir_name) {
                return true;
            }
        } else if pat.starts_with("*.") {
            let ext = &pat[1..];
            if name.ends_with(ext) {
                return true;
            }
        } else if pat.contains('/') {
            let path_str = path.to_string_lossy();
            if path_str.contains(pat) {
                return true;
            }
        } else if name == pat {
            return true;
        }
    }
    false
}

fn build_file_entry(path: &Path) -> Option<FileEntry> {
    let metadata = fs::metadata(path).ok()?;
    let name = path.file_name()?.to_string_lossy().to_string();
    let content_type = detect_content_type(path);
    let size = metadata.len();
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let content_preview = if is_text_type(&content_type) {
        extract_preview(path)
    } else {
        None
    };

    Some(FileEntry {
        path: path.to_path_buf(),
        name,
        content_type,
        size,
        modified,
        tags: Vec::new(),
        content_preview,
    })
}

fn detect_content_type(path: &Path) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "pdf" => "application/pdf",
        "md" | "markdown" => "text/markdown",
        "rs" => "text/rust",
        "py" => "text/python",
        "js" => "text/javascript",
        "ts" => "text/typescript",
        "go" => "text/go",
        "c" | "h" => "text/c",
        "cpp" | "cc" | "hpp" => "text/cpp",
        "java" => "text/java",
        "sh" => "text/shell",
        "json" => "application/json",
        "toml" => "text/toml",
        "yaml" | "yml" => "text/yaml",
        "txt" => "text/plain",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        _ => "application/octet-stream",
    }
    .to_string()
}

fn is_text_type(content_type: &str) -> bool {
    content_type.starts_with("text/")
        || content_type == "application/json"
        || content_type == "application/javascript"
}

fn extract_preview(path: &Path) -> Option<String> {
    let Ok(mut file) = fs::File::open(path) else {
        return None;
    };
    let mut buf = vec![0u8; 4096];
    let n = file.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    let text = String::from_utf8_lossy(&buf);
    Some(text.chars().take(500).collect())
}

// ─── SemanticSearch ───────────────────────────────────────────────────────────

pub struct SemanticSearch;

impl SemanticSearch {
    pub fn search(index: &FileIndex, query: &str) -> Vec<SearchResult> {
        let query_lower = query.to_lowercase();

        let mut tag_filter: Option<String> = None;
        let mut type_filter: Option<String> = None;
        let mut time_filter: Option<TimeFilter> = None;
        let mut keywords = Vec::new();

        // Parse tag: and type: filters
        for token in query_lower.split_whitespace() {
            if let Some(tag) = token.strip_prefix("tag:") {
                tag_filter = Some(tag.to_string());
            } else if let Some(t) = token.strip_prefix("type:") {
                type_filter = Some(t.to_string());
            }
        }

        // Parse time expressions like "from last week"
        if let Some(rest) = query_lower.strip_prefix("from ") {
            time_filter = Self::parse_time_filter(rest);
        } else if query_lower.contains(" from ") {
            if let Some(pos) = query_lower.find(" from ") {
                let rest = &query_lower[pos + 6..];
                time_filter = Self::parse_time_filter(rest);
            }
        }

        // Build keyword list (remove filter expressions)
        let mut clean = query_lower.clone();
        clean = clean.replace(&format!("tag:{}", tag_filter.as_deref().unwrap_or("")), "");
        clean = clean.replace(&format!("type:{}", type_filter.as_deref().unwrap_or("")), "");
        if let Some(ref tf) = time_filter {
            let time_str = match tf {
                TimeFilter::After(_) => query_lower[query_lower.find("from ").unwrap_or(0)..].to_string(),
                TimeFilter::Range(_, _) => query_lower[query_lower.find("from ").unwrap_or(0)..].to_string(),
            };
            clean = clean.replace(&time_str, "");
        }
        let clean = clean.trim();
        if !clean.is_empty() {
            keywords = clean
                .split_whitespace()
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        let mut results = Vec::new();

        for entry in index.entries().values() {
            // Apply filters
            if let Some(ref tag) = tag_filter {
                if !entry.tags.iter().any(|t| t.to_lowercase() == *tag) {
                    continue;
                }
            }
            if let Some(ref t) = type_filter {
                if !entry.content_type.to_lowercase().contains(t) {
                    continue;
                }
            }
            if let Some(ref tf) = time_filter {
                if !tf.matches(entry.modified) {
                    continue;
                }
            }

            // Score keywords
            let (score, matched) = Self::score_entry(entry, &keywords);

            if !keywords.is_empty() && score == 0.0 {
                continue;
            }

            results.push(SearchResult {
                entry: entry.clone(),
                score,
                matched_terms: matched,
            });
        }

        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results.truncate(50);
        results
    }

    fn score_entry(entry: &FileEntry, keywords: &[String]) -> (f32, Vec<String>) {
        if keywords.is_empty() {
            return (1.0, vec![]);
        }

        let name_lower = entry.name.to_lowercase();
        let path_lower = entry.path.to_string_lossy().to_lowercase();
        let tags_lower: Vec<String> = entry.tags.iter().map(|t| t.to_lowercase()).collect();
        let preview_lower = entry
            .content_preview
            .as_ref()
            .map(|p| p.to_lowercase())
            .unwrap_or_default();

        let mut score = 0.0f32;
        let mut matched = Vec::new();

        for kw in keywords {
            let mut term_score = 0.0f32;
            if name_lower.contains(kw) {
                term_score = term_score.max(1.0);
            }
            if tags_lower.iter().any(|t| t.contains(kw)) {
                term_score = term_score.max(0.9);
            }
            if path_lower.contains(kw) {
                term_score = term_score.max(0.6);
            }
            if preview_lower.contains(kw) {
                term_score = term_score.max(0.5);
            }
            if term_score > 0.0 {
                score += term_score;
                matched.push(kw.clone());
            }
        }

        score = score / keywords.len() as f32;
        (score, matched)
    }

    fn parse_time_filter(s: &str) -> Option<TimeFilter> {
        let s = s.trim().to_lowercase();
        let now = Local::now();
        let today = now.date_naive();

        match s.as_str() {
            "today" => {
                let start = today.and_hms_opt(0, 0, 0)?;
                let dt = Local.from_local_datetime(&start).single()?;
                Some(TimeFilter::After(dt.timestamp() as u64))
            }
            "yesterday" => {
                let yesterday = today.pred_opt()?;
                let start = yesterday.and_hms_opt(0, 0, 0)?;
                let dt = Local.from_local_datetime(&start).single()?;
                Some(TimeFilter::After(dt.timestamp() as u64))
            }
            "last week" => {
                let ts = now.timestamp() - 7 * 24 * 60 * 60;
                Some(TimeFilter::After(ts as u64))
            }
            "last month" => {
                let ts = now.timestamp() - 30 * 24 * 60 * 60;
                Some(TimeFilter::After(ts as u64))
            }
            "this week" => {
                let weekday = now.weekday().num_days_from_monday() as i64;
                let week_start = today - chrono::Duration::days(weekday);
                let start = week_start.and_hms_opt(0, 0, 0)?;
                let dt = Local.from_local_datetime(&start).single()?;
                Some(TimeFilter::After(dt.timestamp() as u64))
            }
            "this month" => {
                let start = NaiveDate::from_ymd_opt(now.year(), now.month(), 1)?;
                let start = start.and_hms_opt(0, 0, 0)?;
                let dt = Local.from_local_datetime(&start).single()?;
                Some(TimeFilter::After(dt.timestamp() as u64))
            }
            "this year" | "from this year" => {
                let start = NaiveDate::from_ymd_opt(now.year(), 1, 1)?;
                let start = start.and_hms_opt(0, 0, 0)?;
                let dt = Local.from_local_datetime(&start).single()?;
                Some(TimeFilter::After(dt.timestamp() as u64))
            }
            "last year" => {
                let start = NaiveDate::from_ymd_opt(now.year() - 1, 1, 1)?;
                let start = start.and_hms_opt(0, 0, 0)?;
                let start_dt = Local.from_local_datetime(&start).single()?;
                let end = NaiveDate::from_ymd_opt(now.year(), 1, 1)?;
                let end = end.and_hms_opt(0, 0, 0)?;
                let end_dt = Local.from_local_datetime(&end).single()?;
                Some(TimeFilter::Range(
                    start_dt.timestamp() as u64,
                    end_dt.timestamp() as u64,
                ))
            }
            _ => {
                // Try to parse as year
                if let Ok(year) = s.parse::<i32>() {
                    if year >= 1970 && year <= 2100 {
                        let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
                        let start = start.and_hms_opt(0, 0, 0)?;
                        let start_dt = Local.from_local_datetime(&start).single()?;
                        let end = NaiveDate::from_ymd_opt(year + 1, 1, 1)?;
                        let end = end.and_hms_opt(0, 0, 0)?;
                        let end_dt = Local.from_local_datetime(&end).single()?;
                        return Some(TimeFilter::Range(
                            start_dt.timestamp() as u64,
                            end_dt.timestamp() as u64,
                        ));
                    }
                }
                // Try to parse as month name
                if let Some(month) = parse_month(&s) {
                    let start = NaiveDate::from_ymd_opt(now.year(), month, 1)?;
                    let start = start.and_hms_opt(0, 0, 0)?;
                    let start_dt = Local.from_local_datetime(&start).single()?;
                    let end = if month == 12 {
                        NaiveDate::from_ymd_opt(now.year() + 1, 1, 1)?
                    } else {
                        NaiveDate::from_ymd_opt(now.year(), month + 1, 1)?
                    };
                    let end = end.and_hms_opt(0, 0, 0)?;
                    let end_dt = Local.from_local_datetime(&end).single()?;
                    return Some(TimeFilter::Range(
                        start_dt.timestamp() as u64,
                        end_dt.timestamp() as u64,
                    ));
                }
                None
            }
        }
    }
}

enum TimeFilter {
    After(u64),
    Range(u64, u64),
}

impl TimeFilter {
    fn matches(&self, modified: u64) -> bool {
        match self {
            TimeFilter::After(ts) => modified >= *ts,
            TimeFilter::Range(start, end) => modified >= *start && modified < *end,
        }
    }
}

fn parse_month(s: &str) -> Option<u32> {
    match s {
        "january" | "jan" => Some(1),
        "february" | "feb" => Some(2),
        "march" | "mar" => Some(3),
        "april" | "apr" => Some(4),
        "may" => Some(5),
        "june" | "jun" => Some(6),
        "july" | "jul" => Some(7),
        "august" | "aug" => Some(8),
        "september" | "sep" | "sept" => Some(9),
        "october" | "oct" => Some(10),
        "november" | "nov" => Some(11),
        "december" | "dec" => Some(12),
        _ => None,
    }
}

// ─── AutoTagger ───────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct RulesConfig {
    #[serde(default)]
    rule: Vec<CustomRule>,
}

#[derive(Debug, Deserialize, Clone)]
struct CustomRule {
    pattern: String,
    value: String,
    tags: Vec<String>,
}

pub struct AutoTagger {
    custom_rules: Vec<CustomRule>,
}

impl AutoTagger {
    pub fn new() -> Self {
        let mut rules = Vec::new();
        if let Ok(home) = std::env::var("HOME") {
            let path = PathBuf::from(home).join(".config/auraos/semantic-rules.toml");
            if path.exists() {
                if let Ok(content) = fs::read_to_string(&path) {
                    match toml::from_str::<RulesConfig>(&content) {
                        Ok(config) => rules = config.rule,
                        Err(e) => {
                            log::warn!("[semantic-fs] Failed to parse custom rules: {}", e)
                        }
                    }
                }
            }
        }
        Self { custom_rules: rules }
    }

    pub fn tag(&self, entry: &mut FileEntry) {
        let path_str = entry.path.to_string_lossy().to_lowercase();
        let name_lower = entry.name.to_lowercase();
        let ext = entry
            .path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        // Built-in rules
        if path_str.contains("work") || path_str.contains("project") {
            Self::add_tag(entry, "work");
        }
        if path_str.contains("personal") || path_str.contains("family") {
            Self::add_tag(entry, "personal");
        }
        if ext == "pdf" && path_str.contains("tax") {
            Self::add_tag(entry, "tax");
        }

        // Photos in photos/YYYY/MM
        if entry.content_type.starts_with("image/") {
            Self::add_tag(entry, "photos");
            if let Some(year) = extract_year_from_photos_path(&entry.path) {
                Self::add_tag(entry, &year);
            }
        }

        // Code language tags
        if let Some(lang) = extension_to_language(&ext) {
            Self::add_tag(entry, lang);
        }

        // Custom rules
        for rule in &self.custom_rules {
            match rule.pattern.as_str() {
                "path_contains" => {
                    if path_str.contains(&rule.value.to_lowercase()) {
                        for tag in &rule.tags {
                            Self::add_tag(entry, tag);
                        }
                    }
                }
                "name_contains" => {
                    if name_lower.contains(&rule.value.to_lowercase()) {
                        for tag in &rule.tags {
                            Self::add_tag(entry, tag);
                        }
                    }
                }
                "extension" => {
                    let rule_ext = rule.value.trim_start_matches('.').to_lowercase();
                    if ext == rule_ext {
                        for tag in &rule.tags {
                            Self::add_tag(entry, tag);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn add_tag(entry: &mut FileEntry, tag: &str) {
        let tag = tag.to_string();
        if !entry.tags.contains(&tag) {
            entry.tags.push(tag);
        }
    }
}

fn extract_year_from_photos_path(path: &Path) -> Option<String> {
    let components: Vec<_> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    for (i, comp) in components.iter().enumerate() {
        if comp.to_lowercase() == "photos" && i + 1 < components.len() {
            let next = &components[i + 1];
            if next.len() == 4 && next.chars().all(|c| c.is_ascii_digit()) {
                return Some(next.clone());
            }
        }
    }
    None
}

fn extension_to_language(ext: &str) -> Option<&'static str> {
    match ext {
        "rs" => Some("rust"),
        "py" => Some("python"),
        "js" => Some("javascript"),
        "ts" => Some("typescript"),
        "go" => Some("go"),
        "c" | "h" => Some("c"),
        "cpp" | "cc" | "hpp" => Some("cpp"),
        "java" => Some("java"),
        "sh" => Some("shell"),
        "rb" => Some("ruby"),
        "php" => Some("php"),
        "swift" => Some("swift"),
        "kt" => Some("kotlin"),
        "scala" => Some("scala"),
        "r" => Some("r"),
        "lua" => Some("lua"),
        _ => None,
    }
}

// ─── KnowledgeGraph ───────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Relationship {
    References(PathBuf),
    ReferencedBy(PathBuf),
    Person(String),
}

pub struct KnowledgeGraph {
    relationships: HashMap<PathBuf, Vec<Relationship>>,
}

impl KnowledgeGraph {
    pub fn new() -> Self {
        Self {
            relationships: HashMap::new(),
        }
    }

    pub fn analyze_file(&mut self, entry: &FileEntry) {
        let path = &entry.path;
        let mut rels = Vec::new();

        // Parse markdown links
        if entry.content_type == "text/markdown" {
            if let Some(links) = extract_markdown_links(path) {
                for link in links {
                    rels.push(Relationship::References(link.clone()));
                    self.add_reverse_relationship(&link, path);
                }
            }
        }

        // Parse code imports
        if entry.content_type.starts_with("text/")
            && !entry.content_type.starts_with("text/markdown")
        {
            if let Some(imports) = extract_code_imports(path, &entry.content_type) {
                for import in imports {
                    rels.push(Relationship::References(import.clone()));
                    self.add_reverse_relationship(&import, path);
                }
            }
        }

        // File header author
        if let Some(author) = extract_file_author(entry) {
            rels.push(Relationship::Person(author));
        }

        // Git author
        if let Some(git_author) = extract_git_author(path) {
            rels.push(Relationship::Person(git_author));
        }

        if !rels.is_empty() {
            self.relationships.insert(path.clone(), rels);
        }
    }

    pub fn analyze_all(&mut self, entries: &HashMap<PathBuf, FileEntry>) {
        self.relationships.clear();
        for entry in entries.values() {
            self.analyze_file(entry);
        }
    }

    pub fn related_files(&self, path: &Path) -> Vec<PathBuf> {
        let mut results = HashSet::new();

        // Files this file references
        if let Some(rels) = self.relationships.get(path) {
            for rel in rels {
                if let Relationship::References(p) = rel {
                    results.insert(p.clone());
                }
            }
        }

        // Files that reference this file
        for (other_path, rels) in &self.relationships {
            if other_path == path {
                continue;
            }
            for rel in rels {
                if let Relationship::ReferencedBy(p) = rel {
                    if p == path {
                        results.insert(other_path.clone());
                    }
                }
            }
        }

        results.into_iter().collect()
    }

    pub fn people_for_file(&self, path: &Path) -> Vec<String> {
        let mut people = HashSet::new();
        if let Some(rels) = self.relationships.get(path) {
            for rel in rels {
                if let Relationship::Person(name) = rel {
                    people.insert(name.clone());
                }
            }
        }
        people.into_iter().collect()
    }

    fn add_reverse_relationship(&mut self, target: &Path, source: &Path) {
        let entry = self
            .relationships
            .entry(target.to_path_buf())
            .or_default();
        entry.push(Relationship::ReferencedBy(source.to_path_buf()));
    }
}

fn extract_markdown_links(path: &Path) -> Option<Vec<PathBuf>> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > 10 * 1024 * 1024 {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    let re = Regex::new(r"\[([^\]]*)\]\(([^)]+)\)").ok()?;
    let dir = path.parent()?;
    let mut links = Vec::new();

    for cap in re.captures_iter(&content) {
        let link = &cap[2];
        if link.starts_with("http://")
            || link.starts_with("https://")
            || link.starts_with("mailto:")
        {
            continue;
        }
        let resolved = dir.join(link);
        if resolved.exists() {
            links.push(resolved.canonicalize().unwrap_or(resolved));
        }
    }

    Some(links)
}

fn extract_code_imports(path: &Path, content_type: &str) -> Option<Vec<PathBuf>> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > 10 * 1024 * 1024 {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    let dir = path.parent()?;
    let mut imports = Vec::new();

    match content_type {
        "text/rust" => {
            let re = Regex::new(r"mod\s+(\w+);").ok()?;
            for cap in re.captures_iter(&content) {
                let name = &cap[1];
                let candidates = [
                    dir.join(format!("{}.rs", name)),
                    dir.join(name).join("mod.rs"),
                ];
                for cand in &candidates {
                    if cand.exists() {
                        imports.push(cand.canonicalize().unwrap_or(cand.clone()));
                        break;
                    }
                }
            }
        }
        "text/python" => {
            let re = Regex::new(r"^(?:from\s+([\w.]+)\s+import|import\s+([\w.]+))")
                .ok()?;
            for cap in re.captures_iter(&content) {
                let module = cap.get(1).or_else(|| cap.get(2))?.as_str();
                let parts: Vec<_> = module.split('.').collect();
                let candidate = dir.join(format!("{}.py", parts.join("/")));
                if candidate.exists() {
                    imports.push(candidate.canonicalize().unwrap_or(candidate));
                } else if parts.len() > 1 {
                    let candidate = dir
                        .join(parts[0])
                        .join(format!("{}.py", parts[1..].join("/")));
                    if candidate.exists() {
                        imports.push(candidate.canonicalize().unwrap_or(candidate));
                    }
                }
            }
        }
        "text/javascript" | "text/typescript" => {
            let re = Regex::new(r#"import\s+.*?from\s+['"]([^'"]+)['"]"#).ok()?;
            for cap in re.captures_iter(&content) {
                let module = &cap[1];
                if module.starts_with('.') {
                    let candidate = dir.join(module);
                    let with_ext = if candidate.extension().is_none() {
                        candidate.with_extension("js")
                    } else {
                        candidate.clone()
                    };
                    if with_ext.exists() {
                        imports.push(with_ext.canonicalize().unwrap_or(with_ext));
                    } else if content_type == "text/typescript" {
                        let ts_ext = candidate.with_extension("ts");
                        if ts_ext.exists() {
                            imports.push(ts_ext.canonicalize().unwrap_or(ts_ext));
                        }
                    }
                }
            }
        }
        "text/c" | "text/cpp" => {
            let re = Regex::new(r#"#include\s+"([^"]+)""#).ok()?;
            for cap in re.captures_iter(&content) {
                let header = &cap[1];
                let candidate = dir.join(header);
                if candidate.exists() {
                    imports.push(candidate.canonicalize().unwrap_or(candidate));
                }
            }
        }
        _ => {}
    }

    Some(imports)
}

fn extract_file_author(entry: &FileEntry) -> Option<String> {
    let preview = entry.content_preview.as_ref()?;
    let re =
        Regex::new(r"(?i)(?:author|written by|created by|@author)[:=\s]+([^\n]+)").ok()?;
    re.captures(preview)
        .map(|cap| cap[1].trim().to_string())
}

fn extract_git_author(path: &Path) -> Option<String> {
    let dir = path.parent()?;
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("log")
        .arg("--format=%an")
        .arg("-1")
        .arg("--")
        .arg(path.file_name()?)
        .output()
        .ok()?;

    if output.status.success() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

// ─── SemanticFs Service ───────────────────────────────────────────────────────

pub struct SemanticFs {
    pub index: Arc<RwLock<FileIndex>>,
    pub tagger: Arc<RwLock<AutoTagger>>,
    pub graph: Arc<RwLock<KnowledgeGraph>>,
}

impl SemanticFs {
    pub fn new() -> Self {
        Self {
            index: Arc::new(RwLock::new(FileIndex::new())),
            tagger: Arc::new(RwLock::new(AutoTagger::new())),
            graph: Arc::new(RwLock::new(KnowledgeGraph::new())),
        }
    }

    pub fn scan(&self) -> Vec<FileEntry> {
        let mut index = self.index.write().unwrap();
        let old_entries: HashMap<PathBuf, FileEntry> = index.entries.clone();
        index.scan();

        let mut newly_tagged = Vec::new();

        {
            let tagger = self.tagger.read().unwrap();
            for entry in index.entries.values_mut() {
                tagger.tag(entry);
            }
        }

        // Detect newly tagged files
        for (path, entry) in &index.entries {
            let old_tags: HashSet<_> = old_entries
                .get(path)
                .map(|e| e.tags.iter().cloned().collect())
                .unwrap_or_default();
            let new_tags: HashSet<_> = entry.tags.iter().cloned().collect();
            if !new_tags.is_subset(&old_tags) {
                newly_tagged.push(entry.clone());
            }
        }

        // Update knowledge graph
        {
            let mut graph = self.graph.write().unwrap();
            graph.analyze_all(&index.entries);
        }

        newly_tagged
    }

    pub fn search(&self, query: &str) -> Vec<SearchResult> {
        let index = self.index.read().unwrap();
        SemanticSearch::search(&index, query)
    }

    pub fn tags_for_path(&self, path: &Path) -> Option<Vec<String>> {
        let index = self.index.read().unwrap();
        index.get(path).map(|e| e.tags.clone())
    }

    pub fn index_status(&self) -> serde_json::Value {
        let index = self.index.read().unwrap();
        serde_json::json!({
            "file_count": index.file_count(),
            "last_scan": index.last_scan_time(),
        })
    }

    pub fn related_files(&self, path: &Path) -> Vec<PathBuf> {
        let graph = self.graph.read().unwrap();
        graph.related_files(path)
    }
}
