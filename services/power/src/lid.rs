//! Laptop lid state monitoring

use std::path::Path;

#[allow(dead_code)]
const SYSFS_LID: &str = "/sys/class/power_supply";
const ACPI_LID: &str = "/sys/class/acpi";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidState {
    Open,
    Closed,
    Unknown,
}

pub struct LidSwitch {
    pub state: LidState,
    pub path: std::path::PathBuf,
}

impl LidSwitch {
    pub fn detect() -> Option<Self> {
        // Try ACPI lid first
        if let Ok(entries) = std::fs::read_dir(ACPI_LID) {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("lid") {
                    let state_path = entry.path().join("state");
                    if state_path.exists() {
                        return Self::read_from(&state_path);
                    }
                }
            }
        }

        // Fallback: check input devices
        if let Ok(entries) = std::fs::read_dir("/sys/class/input") {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("input") {
                    let device_name = entry.path().join("device/name");
                    if let Ok(n) = std::fs::read_to_string(&device_name) {
                        if n.to_lowercase().contains("lid") {
                            let state_path = entry.path().join("device/state");
                            if state_path.exists() {
                                return Self::read_from(&state_path);
                            }
                        }
                    }
                }
            }
        }

        None
    }

    fn read_from(path: &Path) -> Option<Self> {
        let s = std::fs::read_to_string(path).ok()?;
        let state = match s.trim() {
            "open" => LidState::Open,
            "closed" => LidState::Closed,
            _ => LidState::Unknown,
        };
        Some(LidSwitch {
            state,
            path: path.to_path_buf(),
        })
    }

    pub fn refresh(&mut self) {
        if let Ok(s) = std::fs::read_to_string(&self.path) {
            self.state = match s.trim() {
                "open" => LidState::Open,
                "closed" => LidState::Closed,
                _ => LidState::Unknown,
            };
        }
    }
}
