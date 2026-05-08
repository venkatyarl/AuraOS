//! File browser state machine

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Current state of the file browser
#[derive(Debug, Clone)]
pub struct BrowserState {
    /// Current directory path (DEFS path or host path in Phase 1)
    pub current_path: PathBuf,
    /// Selected item indices
    pub selection: Vec<usize>,
    /// View mode
    pub view_mode: ViewMode,
    /// Sort order
    pub sort_order: SortOrder,
    /// Search query (active search or empty)
    pub search: Option<String>,
    /// Navigation history for back/forward
    pub history: Vec<PathBuf>,
    pub history_pos: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    /// Large icon grid with previews
    Grid,
    /// Compact list with metadata columns
    List,
    /// Time-ordered stream of particles
    Timeline,
    /// Semantic clusters by AI tags
    Semantic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    NameAsc,
    NameDesc,
    DateDesc,
    DateAsc,
    SizeDesc,
    SizeAsc,
    RelevanceDesc, // for search results
}

impl BrowserState {
    pub fn new(start_path: impl Into<PathBuf>) -> Self {
        let path = start_path.into();
        Self {
            current_path: path.clone(),
            selection: Vec::new(),
            view_mode: ViewMode::Grid,
            sort_order: SortOrder::DateDesc,
            search: None,
            history: vec![path],
            history_pos: 0,
        }
    }

    pub fn navigate_to(&mut self, path: PathBuf) {
        // Truncate forward history on new navigation
        self.history.truncate(self.history_pos + 1);
        self.history.push(path.clone());
        self.history_pos = self.history.len() - 1;
        self.current_path = path;
        self.selection.clear();
    }

    pub fn go_back(&mut self) -> bool {
        if self.history_pos == 0 {
            return false;
        }
        self.history_pos -= 1;
        self.current_path = self.history[self.history_pos].clone();
        self.selection.clear();
        true
    }

    pub fn go_forward(&mut self) -> bool {
        if self.history_pos + 1 >= self.history.len() {
            return false;
        }
        self.history_pos += 1;
        self.current_path = self.history[self.history_pos].clone();
        self.selection.clear();
        true
    }

    pub fn set_view(&mut self, mode: ViewMode) {
        self.view_mode = mode;
    }

    pub fn toggle_select(&mut self, index: usize) {
        if let Some(pos) = self.selection.iter().position(|&i| i == index) {
            self.selection.remove(pos);
        } else {
            self.selection.push(index);
        }
    }
}

/// The main file browser — orchestrates state and particle loading
pub struct FileBrowser {
    pub state: BrowserState,
}

impl FileBrowser {
    pub fn new() -> Self {
        // Phase 1: start at home directory; Phase 4: start at DEFS root
        let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
        Self {
            state: BrowserState::new(home),
        }
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            state: BrowserState::new(path),
        }
    }

    /// List items at current path
    pub fn list_current(&self) -> Vec<BrowserEntry> {
        let mut entries = list_directory(&self.state.current_path);
        if let Some(ref query) = self.state.search {
            let q = query.to_lowercase();
            entries.retain(|e| e.name.to_lowercase().contains(&q));
        }
        entries
    }
}

impl Default for FileBrowser {
    fn default() -> Self {
        Self::new()
    }
}

/// An entry in the browser listing
#[derive(Debug, Clone)]
pub struct BrowserEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub modified: Option<u64>,
    /// DEFS semantic tags (empty in Phase 1)
    pub tags: Vec<String>,
}

fn list_directory(path: &std::path::Path) -> Vec<BrowserEntry> {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let meta = e.metadata().ok();
            BrowserEntry {
                name: e.file_name().to_string_lossy().to_string(),
                path: e.path(),
                is_dir: meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                size_bytes: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                modified: meta.as_ref().and_then(|m| {
                    m.modified().ok().and_then(|t| {
                        t.duration_since(std::time::UNIX_EPOCH)
                            .ok()
                            .map(|d| d.as_secs())
                    })
                }),
                tags: vec![],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_forward_navigation() {
        let mut state = BrowserState::new("/tmp");
        state.navigate_to(PathBuf::from("/tmp/a"));
        state.navigate_to(PathBuf::from("/tmp/a/b"));
        assert_eq!(state.current_path, PathBuf::from("/tmp/a/b"));
        assert!(state.go_back());
        assert_eq!(state.current_path, PathBuf::from("/tmp/a"));
        assert!(state.go_back());
        assert_eq!(state.current_path, PathBuf::from("/tmp"));
        assert!(!state.go_back()); // at root of history
        assert!(state.go_forward());
        assert_eq!(state.current_path, PathBuf::from("/tmp/a"));
    }
}
