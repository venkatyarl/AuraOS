//! Thermal monitoring via Linux sysfs

use serde::{Serialize, Deserialize};
use std::path::Path;

const SYSFS_THERMAL: &str = "/sys/class/thermal";
#[allow(dead_code)]
const SYSFS_HWMON: &str = "/sys/class/hwmon";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThermalStatus {
    Cool,
    Normal,
    Warm,
    Hot,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalZone {
    pub name: String,
    pub temp_millicelsius: i64,
    pub status: ThermalStatus,
    pub trip_points: Vec<TripPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TripPoint {
    pub temp_millicelsius: i64,
    pub kind: String,
}

impl ThermalZone {
    pub fn enumerate() -> Vec<Self> {
        let mut zones = Vec::new();
        let path = Path::new(SYSFS_THERMAL);
        if !path.exists() {
            return zones;
        }

        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(e) => {
                log::warn!("[power] Failed to read thermal sysfs: {}", e);
                return zones;
            }
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            if name.starts_with("thermal_zone") {
                if let Some(zone) = Self::read(&name, &p) {
                    zones.push(zone);
                }
            }
        }
        zones
    }

    fn read(name: &str, path: &Path) -> Option<Self> {
        let temp = std::fs::read_to_string(path.join("temp")).ok()?
            .trim().parse().ok()?;
        let zone_type = std::fs::read_to_string(path.join("type")).ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| name.to_string());

        let status = classify_temp(temp);
        let trip_points = read_trip_points(path);

        Some(ThermalZone {
            name: zone_type,
            temp_millicelsius: temp,
            status,
            trip_points,
        })
    }
}

fn classify_temp(temp: i64) -> ThermalStatus {
    let c = temp / 1000;
    match c {
        ..=30 => ThermalStatus::Cool,
        31..=55 => ThermalStatus::Normal,
        56..=75 => ThermalStatus::Warm,
        76..=90 => ThermalStatus::Hot,
        _ => ThermalStatus::Critical,
    }
}

fn read_trip_points(path: &Path) -> Vec<TripPoint> {
    let mut trips = Vec::new();
    for i in 0..=9 {
        let temp_file = path.join(format!("trip_point_{i}_temp"));
        let type_file = path.join(format!("trip_point_{i}_type"));
        if let (Ok(t), Ok(k)) = (
            std::fs::read_to_string(&temp_file),
            std::fs::read_to_string(&type_file)
        ) {
            if let Ok(temp) = t.trim().parse::<i64>() {
                trips.push(TripPoint {
                    temp_millicelsius: temp,
                    kind: k.trim().to_string(),
                });
            }
        }
    }
    trips
}
