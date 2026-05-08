//! Surface Management — App launcher and running surface cards
//!
//! Surfaces are the AuraOS replacement for "windows". Instead of OS chrome,
//! apps render as fluid cards that can be repositioned, stacked, and dissolved.
//!
//! Phase 4 v1: App grid overlay + surface cards. Apps spawn as external
//! processes; their windows float above the shell. Surface cards track them.

use std::process::{Child, Command, Stdio};

/// A registered application that can be launched
#[derive(Debug, Clone)]
pub struct App {
    pub id: &'static str,
    pub name: &'static str,
    pub _icon: &'static str, // Unicode emoji or symbol
    pub command: &'static [&'static str],
    pub _category: AppCategory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    System,
    Productivity,
    Media,
    Development,
    Utility,
}

/// A running surface — visual representation of an open app
#[derive(Debug)]
pub struct Surface {
    pub id: u64,
    pub _app_id: String,
    pub title: String,
    /// Screen bounds: (x, y, width, height) in pixels
    pub bounds: (f32, f32, f32, f32),
    pub focused: bool,
    pub process: Option<Child>,
}

/// Manages app registry, launcher grid, and open surfaces
pub struct SurfaceManager {
    pub apps: Vec<App>,
    pub surfaces: Vec<Surface>,
    next_id: u64,
    pub app_grid_visible: bool,
    pub selected_app_index: usize,
    pub focused_surface_id: Option<u64>,
}

impl SurfaceManager {
    pub fn new() -> Self {
        Self {
            apps: vec![
                App {
                    id: "files",
                    name: "Files",
                    _icon: "📁",
                    command: &["aura-files"],
                    _category: AppCategory::System,
                },
                App {
                    id: "settings",
                    name: "Settings",
                    _icon: "⚙️",
                    command: &["aura-settings"],
                    _category: AppCategory::System,
                },
                App {
                    id: "terminal",
                    name: "Terminal",
                    _icon: "⌨️",
                    command: &["aura-terminal"],
                    _category: AppCategory::Development,
                },
                App {
                    id: "browser",
                    name: "Browser",
                    _icon: "🌐",
                    command: &["firefox"],
                    _category: AppCategory::Media,
                },
                App {
                    id: "calculator",
                    name: "Calculator",
                    _icon: "🔢",
                    command: &["gnome-calculator"],
                    _category: AppCategory::Utility,
                },
                App {
                    id: "editor",
                    name: "Text Editor",
                    _icon: "📝",
                    command: &["gedit"],
                    _category: AppCategory::Productivity,
                },
            ],
            surfaces: Vec::new(),
            next_id: 1,
            app_grid_visible: false,
            selected_app_index: 0,
            focused_surface_id: None,
        }
    }

    /// Launch an app by its registry index
    pub fn launch_app(&mut self, app_index: usize) -> Option<u64> {
        let app = self.apps.get(app_index)?;
        let id = self.next_id;
        self.next_id += 1;

        println!("[SURFACE] Launching {} (id={})", app.name, id);

        let process = if app.command.is_empty() {
            None
        } else {
            Command::new(app.command[0])
                .args(&app.command[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok()
        };

        if process.is_none() {
            eprintln!("[SURFACE] Failed to launch {}", app.command[0]);
        }

        // Default position: cascade from top-left
        let offset = (self.surfaces.len() as f32) * 40.0;
        let bounds = (120.0 + offset, 80.0 + offset, 640.0, 480.0);

        let surface = Surface {
            id,
            _app_id: app.id.to_string(),
            title: app.name.to_string(),
            bounds,
            focused: true,
            process,
        };

        // Defocus all others
        for s in &mut self.surfaces {
            s.focused = false;
        }
        self.focused_surface_id = Some(id);
        self.surfaces.push(surface);

        Some(id)
    }

    /// Launch an app by its string id (e.g. "files", "terminal")
    pub fn launch_by_id(&mut self, app_id: &str) -> Option<u64> {
        let idx = self.apps.iter().position(|a| a.id == app_id)?;
        self.launch_app(idx)
    }

    /// Close a surface by id
    #[allow(dead_code)]
    pub fn close_surface(&mut self, id: u64) {
        if let Some(pos) = self.surfaces.iter().position(|s| s.id == id) {
            let mut surface = self.surfaces.remove(pos);
            if let Some(mut child) = surface.process.take() {
                let _ = child.kill();
            }
            println!("[SURFACE] Closed surface {}", id);
        }
        // Update focus
        if self.focused_surface_id == Some(id) {
            self.focused_surface_id = self.surfaces.last().map(|s| s.id);
            if let Some(last_id) = self.focused_surface_id {
                if let Some(s) = self.surfaces.iter_mut().find(|s| s.id == last_id) {
                    s.focused = true;
                }
            }
        }
    }

    /// Focus a surface by id
    #[allow(dead_code)]
    pub fn focus_surface(&mut self, id: u64) {
        for s in &mut self.surfaces {
            s.focused = s.id == id;
        }
        self.focused_surface_id = Some(id);
    }

    /// Toggle the app grid visibility
    pub fn toggle_app_grid(&mut self) {
        self.app_grid_visible = !self.app_grid_visible;
        if self.app_grid_visible {
            self.selected_app_index = 0;
        }
    }

    /// Move selection in app grid
    pub fn grid_select_next(&mut self) {
        if !self.apps.is_empty() {
            self.selected_app_index = (self.selected_app_index + 1) % self.apps.len();
        }
    }

    pub fn grid_select_prev(&mut self) {
        if !self.apps.is_empty() {
            self.selected_app_index = self.selected_app_index.checked_sub(1)
                .unwrap_or(self.apps.len() - 1);
        }
    }

    /// Clean up dead processes
    pub fn reap_zombies(&mut self) {
        self.surfaces.retain_mut(|s| {
            if let Some(ref mut child) = s.process {
                match child.try_wait() {
                    Ok(Some(_)) => {
                        println!("[SURFACE] Process for {} exited", s.title);
                        false // Remove
                    }
                    _ => true, // Still running or unknown
                }
            } else {
                true
            }
        });
    }

    /// Number of columns for the app grid based on app count
    pub fn grid_columns(&self) -> usize {
        let count = self.apps.len();
        if count <= 4 { 2 }
        else if count <= 9 { 3 }
        else { 4 }
    }
}

/// Parse a user command and check if it's an app launch request
pub fn parse_app_command(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let mappings: &[(&[&str], &'static str)] = &[
        (&["files", "file manager", "explorer"], "files"),
        (&["settings", "prefs", "preferences", "config"], "settings"),
        (&["terminal", "term", "console", "shell"], "terminal"),
        (&["browser", "web", "internet", "chrome", "firefox"], "browser"),
        (&["calculator", "calc", "math"], "calculator"),
        (&["editor", "text editor", "notepad", "notes"], "editor"),
        (&["apps", "applications", "app grid", "launcher"], "__show_grid"),
    ];

    for (triggers, app_id) in mappings {
        if triggers.iter().any(|t| lower.contains(t)) {
            return Some(app_id);
        }
    }
    None
}
