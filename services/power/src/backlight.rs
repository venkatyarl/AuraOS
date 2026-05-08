//! Backlight control via Linux sysfs

use std::path::Path;

const SYSFS_BACKLIGHT: &str = "/sys/class/backlight";

pub struct Backlight {
    name: String,
    path: std::path::PathBuf,
    max_brightness: u64,
}

impl Backlight {
    pub fn enumerate() -> Vec<Self> {
        let mut backlights = Vec::new();
        let path = Path::new(SYSFS_BACKLIGHT);
        if !path.exists() {
            return backlights;
        }

        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(e) => {
                log::warn!("[power] Failed to read backlight sysfs: {}", e);
                return backlights;
            }
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            if let Some(max) = Self::read_brightness(&p, "max_brightness") {
                backlights.push(Backlight {
                    name,
                    path: p,
                    max_brightness: max,
                });
            }
        }
        backlights
    }

    pub fn name(&self) -> &str { &self.name }

    pub fn current(&self) -> Option<u64> {
        Self::read_brightness(&self.path, "brightness")
    }

    pub fn max(&self) -> u64 { self.max_brightness }

    pub fn percent(&self) -> Option<u8> {
        let cur = self.current()?;
        Some(((cur * 100) / self.max_brightness.max(1)) as u8)
    }

    pub fn set_percent(&self, percent: u8) -> std::io::Result<()> {
        let target = (self.max_brightness * percent as u64) / 100;
        self.set_raw(target)
    }

    pub fn set_raw(&self, value: u64) -> std::io::Result<()> {
        let capped = value.min(self.max_brightness);
        std::fs::write(self.path.join("brightness"), format!("{capped}\n"))
    }

    fn read_brightness(path: &Path, file: &str) -> Option<u64> {
        std::fs::read_to_string(path.join(file))
            .ok()?
            .trim()
            .parse()
            .ok()
    }
}
