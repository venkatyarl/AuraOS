//! Accessibility settings section

use crate::store::{SettingKey, SettingValue, SettingsStore};

pub struct AccessibilitySettings<'a> {
    store: &'a mut SettingsStore,
}

impl<'a> AccessibilitySettings<'a> {
    pub fn new(store: &'a mut SettingsStore) -> Self {
        Self { store }
    }

    pub fn font_size(&self) -> f64 {
        self.store
            .get(&SettingKey::AccessibilityFontSize)
            .and_then(|v| v.as_float())
            .unwrap_or(16.0)
    }

    pub fn set_font_size(&mut self, size: f64) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::AccessibilityFontSize,
            SettingValue::Float(size.clamp(8.0, 48.0)),
        )
    }

    pub fn high_contrast(&self) -> bool {
        self.store
            .get(&SettingKey::AccessibilityHighContrast)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    pub fn reduce_motion(&self) -> bool {
        self.store
            .get(&SettingKey::AccessibilityReduceMotion)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    pub fn tts_speed(&self) -> f64 {
        self.store
            .get(&SettingKey::AccessibilityTtsSpeed)
            .and_then(|v| v.as_float())
            .unwrap_or(1.0)
    }

    pub fn set_tts_speed(&mut self, speed: f64) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::AccessibilityTtsSpeed,
            SettingValue::Float(speed.clamp(0.5, 2.0)),
        )
    }
}
