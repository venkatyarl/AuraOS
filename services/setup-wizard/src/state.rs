//! Persistent wizard state — survives reboots mid-setup

use crate::{SetupConfig, SETUP_STATE_PATH};
use serde::{Serialize, Deserialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct WizardState {
    pub config: SetupConfig,
    pub current_step: String,
    pub started_at: u64,
    pub last_updated: u64,
}

impl WizardState {
    pub fn new() -> Self {
        Self {
            config: SetupConfig::default(),
            current_step: "Welcome".to_string(),
            started_at: now_secs(),
            last_updated: now_secs(),
        }
    }

    pub fn load_or_new() -> Self {
        let path = Path::new(SETUP_STATE_PATH);
        if path.exists() {
            match std::fs::read_to_string(path) {
                Ok(json) => {
                    match serde_json::from_str(&json) {
                        Ok(state) => {
                            log::info!("Resumed setup from step: {}",
                                if let Ok(s) = serde_json::from_str::<WizardState>(&json) { s.current_step } else { "unknown".to_string() });
                            return state;
                        }
                        Err(e) => log::warn!("Corrupt setup state, starting fresh: {}", e),
                    }
                }
                Err(e) => log::warn!("Could not read setup state: {}", e),
            }
        }
        Self::new()
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        self.last_updated = now_secs();
        let json = serde_json::to_string_pretty(self).unwrap();
        let path = Path::new(SETUP_STATE_PATH);
        let tmp = path.with_extension("json.tmp");
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/opt/auraos/settings")))?;
        std::fs::write(&tmp, json)?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn advance_step(&mut self, next: &str) {
        self.current_step = next.to_string();
    }
}

impl Default for WizardState {
    fn default() -> Self { Self::new() }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
