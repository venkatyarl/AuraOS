//! Display settings section

use crate::store::{SettingKey, SettingValue, SettingsStore};

pub struct DisplaySettings<'a> {
    store: &'a mut SettingsStore,
}

impl<'a> DisplaySettings<'a> {
    pub fn new(store: &'a mut SettingsStore) -> Self {
        Self { store }
    }

    pub fn brightness(&self) -> f64 {
        self.store
            .get(&SettingKey::DisplayBrightness)
            .and_then(|v| v.as_float())
            .unwrap_or(0.8)
    }

    pub fn set_brightness(&mut self, value: f64) -> Result<(), std::io::Error> {
        let clamped = value.clamp(0.0, 1.0);
        self.store
            .set(SettingKey::DisplayBrightness, SettingValue::Float(clamped))
    }

    pub fn theme(&self) -> String {
        self.store
            .get(&SettingKey::DisplayTheme)
            .and_then(|v| v.as_str())
            .unwrap_or("aura-dark")
            .to_string()
    }

    pub fn set_theme(&mut self, theme: impl Into<String>) -> Result<(), std::io::Error> {
        self.store
            .set(SettingKey::DisplayTheme, SettingValue::String(theme.into()))
    }

    pub fn night_mode(&self) -> bool {
        self.store
            .get(&SettingKey::DisplayNightMode)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    pub fn toggle_night_mode(&mut self) -> Result<(), std::io::Error> {
        let current = self.night_mode();
        self.store
            .set(SettingKey::DisplayNightMode, SettingValue::Bool(!current))
    }
}
