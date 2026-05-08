//! Power profile management
//!
//! Controls CPU governor, screen timeout, and performance settings.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerProfile {
    /// Maximum performance, no power saving
    Performance,
    /// Balanced — default
    Balanced,
    /// Power saver — reduced CPU, shorter timeouts
    PowerSaver,
    /// Silent — no fans, throttled
    Silent,
}

pub struct PowerProfileManager {
    current: PowerProfile,
}

impl PowerProfileManager {
    pub fn new() -> Self {
        Self { current: PowerProfile::Balanced }
    }

    pub fn current(&self) -> PowerProfile { self.current }

    pub fn set(&mut self, profile: PowerProfile) -> std::io::Result<()> {
        self.current = profile;
        self.apply_cpu_governor(profile)?;
        log::info!("Power profile set to {:?}", profile);
        Ok(())
    }

    fn apply_cpu_governor(&self, profile: PowerProfile) -> std::io::Result<()> {
        let governor = match profile {
            PowerProfile::Performance => "performance",
            PowerProfile::Balanced => "schedutil",
            PowerProfile::PowerSaver => "powersave",
            PowerProfile::Silent => "powersave",
        };

        // Try to set on all CPUs
        for entry in std::fs::read_dir("/sys/devices/system/cpu")? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("cpu") && name.chars().nth(3).map(|c| c.is_ascii_digit()).unwrap_or(false) {
                let path = entry.path().join("cpufreq/scaling_governor");
                if path.exists() {
                    let _ = std::fs::write(&path, format!("{governor}\n"));
                }
            }
        }
        Ok(())
    }

    pub fn auto_select(batteries: &[crate::battery::Battery]) -> PowerProfile {
        let on_battery = batteries.iter().any(|b| {
            b.present && matches!(b.status, crate::battery::BatteryStatus::Discharging)
        });
        let low_battery = batteries.iter().any(|b| {
            b.present && b.capacity_percent < 20
        });

        if low_battery {
            PowerProfile::PowerSaver
        } else if on_battery {
            PowerProfile::Balanced
        } else {
            PowerProfile::Performance
        }
    }
}
