//! Battery monitoring via Linux sysfs

use serde::{Serialize, Deserialize};
use std::path::Path;

const SYSFS_POWER: &str = "/sys/class/power_supply";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatteryStatus {
    Charging,
    Discharging,
    Full,
    NotPresent,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Battery {
    pub name: String,
    pub status: BatteryStatus,
    pub capacity_percent: u8,
    pub energy_now_mwh: Option<u64>,
    pub energy_full_mwh: Option<u64>,
    pub voltage_mv: Option<u64>,
    pub present: bool,
}

impl Battery {
    pub fn enumerate() -> Vec<Self> {
        let mut batteries = Vec::new();
        let path = Path::new(SYSFS_POWER);
        if !path.exists() {
            return batteries;
        }

        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(e) => {
                log::warn!("[power] Failed to read power sysfs: {}", e);
                return batteries;
            }
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();

            // Batteries typically start with BAT
            if name.starts_with("BAT") {
                if let Some(bat) = Self::read(&name, &p) {
                    batteries.push(bat);
                }
            }
        }
        batteries
    }

    fn read(name: &str, path: &Path) -> Option<Self> {
        let present = read_sysfs_bool(path, "present").unwrap_or(true);
        let status = read_sysfs_string(path, "status")
            .map(|s| parse_status(&s))
            .unwrap_or(BatteryStatus::Unknown);
        let capacity = read_sysfs_u64(path, "capacity").unwrap_or(0) as u8;
        let energy_now = read_sysfs_u64(path, "energy_now");
        let energy_full = read_sysfs_u64(path, "energy_full");
        let voltage = read_sysfs_u64(path, "voltage_now").map(|v| v / 1000);

        Some(Battery {
            name: name.to_string(),
            status,
            capacity_percent: capacity,
            energy_now_mwh: energy_now,
            energy_full_mwh: energy_full,
            voltage_mv: voltage,
            present,
        })
    }

    pub fn time_remaining_minutes(&self) -> Option<u64> {
        if self.status == BatteryStatus::Discharging {
            let power = read_sysfs_u64(
                &Path::new(SYSFS_POWER).join(&self.name),
                "power_now"
            )?;
            if power > 0 {
                let energy = self.energy_now_mwh?;
                return Some((energy * 60) / power);
            }
        }
        None
    }
}

fn parse_status(s: &str) -> BatteryStatus {
    match s.trim() {
        "Charging" => BatteryStatus::Charging,
        "Discharging" => BatteryStatus::Discharging,
        "Full" => BatteryStatus::Full,
        "Not charging" => BatteryStatus::Full,
        _ => BatteryStatus::Unknown,
    }
}

fn read_sysfs_string(path: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(path.join(file)).ok().map(|s| s.trim().to_string())
}

fn read_sysfs_u64(path: &Path, file: &str) -> Option<u64> {
    read_sysfs_string(path, file)?.parse().ok()
}

fn read_sysfs_bool(path: &Path, file: &str) -> Option<bool> {
    match read_sysfs_string(path, file)?.as_str() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}
