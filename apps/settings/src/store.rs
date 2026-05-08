//! Settings persistence — typed key-value store backed by JSON

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// All known setting keys (typed, exhaustive)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SettingKey {
    // Display
    DisplayBrightness,
    DisplayResolution,
    DisplayTheme,
    DisplayScaleFactor,
    DisplayNightMode,
    // Privacy
    PrivacyBiometricEnabled,
    PrivacyDefaultTrustTier,
    PrivacyShareUsageData,
    PrivacyScreenLockTimeout,
    // Fabric
    FabricEnabled,
    FabricAutoConnectHubs,
    FabricTrustedHubs,
    FabricOffloadThreshold, // CPU % above which to offload to Fabric
    // Companion
    CompanionEnabled,
    CompanionWakeWord,
    CompanionVoice,
    CompanionResponseStyle, // "concise" | "detailed"
    CompanionPreferredModel,
    // Accessibility
    AccessibilityFontSize,
    AccessibilityHighContrast,
    AccessibilityReduceMotion,
    AccessibilityTtsSpeed,
    // Custom / extension
    Custom(String),
}

/// A setting value (typed)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    StringList(Vec<String>),
}

impl SettingValue {
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_int(&self) -> Option<i64> {
        if let Self::Int(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_float(&self) -> Option<f64> {
        if let Self::Float(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(v) = self {
            Some(v.as_str())
        } else {
            None
        }
    }
}

/// Typed settings store backed by a JSON file
pub struct SettingsStore {
    path: PathBuf,
    values: HashMap<String, SettingValue>,
}

impl SettingsStore {
    pub fn load(path: impl Into<PathBuf>) -> Result<Self, std::io::Error> {
        let path = path.into();
        let values = if path.exists() {
            let data = std::fs::read(&path)?;
            serde_json::from_slice(&data).unwrap_or_default()
        } else {
            HashMap::new()
        };
        Ok(Self { path, values })
    }

    /// Load from the default system settings path
    pub fn system() -> Result<Self, std::io::Error> {
        Self::load("/opt/auraos/settings/system.json")
    }

    /// Load from the user's settings path
    pub fn user() -> Result<Self, std::io::Error> {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
        Self::load(format!("{home}/.aura/settings.json"))
    }

    pub fn get(&self, key: &SettingKey) -> Option<&SettingValue> {
        self.values.get(&key_to_string(key))
    }

    pub fn set(&mut self, key: SettingKey, value: SettingValue) -> Result<(), std::io::Error> {
        self.values.insert(key_to_string(&key), value);
        self.save()
    }

    pub fn get_or_default(&self, key: &SettingKey, default: SettingValue) -> SettingValue {
        self.get(key).cloned().unwrap_or(default)
    }

    pub fn list_all(&self) -> Vec<(String, &SettingValue)> {
        self.values.iter().map(|(k, v)| (k.clone(), v)).collect()
    }

    fn save(&self) -> Result<(), std::io::Error> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&self.values)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

fn key_to_string(key: &SettingKey) -> String {
    match key {
        SettingKey::Custom(s) => s.clone(),
        other => format!("{other:?}"),
    }
}

/// Default settings for a fresh AuraOS install
pub fn default_settings() -> Vec<(SettingKey, SettingValue)> {
    vec![
        (SettingKey::DisplayBrightness, SettingValue::Float(0.8)),
        (
            SettingKey::DisplayTheme,
            SettingValue::String("aura-dark".into()),
        ),
        (SettingKey::DisplayScaleFactor, SettingValue::Float(1.0)),
        (SettingKey::DisplayNightMode, SettingValue::Bool(false)),
        (
            SettingKey::PrivacyBiometricEnabled,
            SettingValue::Bool(true),
        ),
        (SettingKey::PrivacyDefaultTrustTier, SettingValue::Int(1)),
        (SettingKey::PrivacyScreenLockTimeout, SettingValue::Int(300)),
        (SettingKey::FabricEnabled, SettingValue::Bool(true)),
        (SettingKey::FabricAutoConnectHubs, SettingValue::Bool(true)),
        (SettingKey::FabricOffloadThreshold, SettingValue::Float(0.7)),
        (SettingKey::CompanionEnabled, SettingValue::Bool(true)),
        (
            SettingKey::CompanionWakeWord,
            SettingValue::String("hey aura".into()),
        ),
        (
            SettingKey::CompanionResponseStyle,
            SettingValue::String("concise".into()),
        ),
        (SettingKey::AccessibilityFontSize, SettingValue::Float(16.0)),
        (
            SettingKey::AccessibilityHighContrast,
            SettingValue::Bool(false),
        ),
        (
            SettingKey::AccessibilityReduceMotion,
            SettingValue::Bool(false),
        ),
        (SettingKey::AccessibilityTtsSpeed, SettingValue::Float(1.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_value_accessors() {
        let v = SettingValue::Bool(true);
        assert_eq!(v.as_bool(), Some(true));
        assert!(v.as_int().is_none());

        let v2 = SettingValue::String("dark".into());
        assert_eq!(v2.as_str(), Some("dark"));
    }
}
