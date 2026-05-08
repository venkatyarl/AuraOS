//! AC adapter / power supply monitoring

use std::path::Path;

const SYSFS_POWER: &str = "/sys/class/power_supply";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcStatus {
    Connected,
    Disconnected,
    Unknown,
}

pub struct AcAdapter {
    pub name: String,
    pub status: AcStatus,
    pub online: bool,
}

impl AcAdapter {
    pub fn enumerate() -> Vec<Self> {
        let mut adapters = Vec::new();
        let path = Path::new(SYSFS_POWER);
        if !path.exists() {
            return adapters;
        }

        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(e) => {
                log::debug!("Cannot read {}: {}", SYSFS_POWER, e);
                return adapters;
            }
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let p = entry.path();
            let name = p.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            // AC adapters typically start with ADP or AC or are type "Mains"
            if Self::is_ac_adapter(&name, &p) {
                if let Some(adapter) = Self::read(&name, &p) {
                    adapters.push(adapter);
                }
            }
        }
        adapters
    }

    fn is_ac_adapter(name: &str, path: &Path) -> bool {
        if name.starts_with("ADP") || name.starts_with("AC") || name.starts_with("USB") {
            return true;
        }
        // Check type file
        if let Ok(t) = std::fs::read_to_string(path.join("type")) {
            let t = t.trim();
            if t == "Mains" || t == "USB" {
                return true;
            }
        }
        false
    }

    fn read(name: &str, path: &Path) -> Option<Self> {
        let online = read_sysfs_bool(path, "online").unwrap_or(false);
        let status = if online {
            AcStatus::Connected
        } else {
            AcStatus::Disconnected
        };

        Some(AcAdapter {
            name: name.to_string(),
            status,
            online,
        })
    }
}

fn read_sysfs_bool(path: &Path, file: &str) -> Option<bool> {
    let s = std::fs::read_to_string(path.join(file)).ok()?;
    match s.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}
