//! Companion settings section

use crate::store::{SettingKey, SettingValue, SettingsStore};

pub struct CompanionSettings<'a> {
    store: &'a mut SettingsStore,
}

impl<'a> CompanionSettings<'a> {
    pub fn new(store: &'a mut SettingsStore) -> Self {
        Self { store }
    }

    pub fn enabled(&self) -> bool {
        self.store
            .get(&SettingKey::CompanionEnabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    pub fn wake_word(&self) -> String {
        self.store
            .get(&SettingKey::CompanionWakeWord)
            .and_then(|v| v.as_str())
            .unwrap_or("hey aura")
            .to_string()
    }

    pub fn response_style(&self) -> ResponseStyle {
        match self
            .store
            .get(&SettingKey::CompanionResponseStyle)
            .and_then(|v| v.as_str())
            .unwrap_or("concise")
        {
            "detailed" => ResponseStyle::Detailed,
            _ => ResponseStyle::Concise,
        }
    }

    pub fn set_response_style(&mut self, style: ResponseStyle) -> Result<(), std::io::Error> {
        let s = match style {
            ResponseStyle::Concise => "concise",
            ResponseStyle::Detailed => "detailed",
        };
        self.store.set(
            SettingKey::CompanionResponseStyle,
            SettingValue::String(s.into()),
        )
    }

    pub fn preferred_model(&self) -> Option<String> {
        self.store
            .get(&SettingKey::CompanionPreferredModel)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseStyle {
    Concise,
    Detailed,
}
