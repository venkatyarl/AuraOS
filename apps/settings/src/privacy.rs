//! Privacy settings section

use crate::store::{SettingKey, SettingValue, SettingsStore};

pub struct PrivacySettings<'a> {
    store: &'a mut SettingsStore,
}

impl<'a> PrivacySettings<'a> {
    pub fn new(store: &'a mut SettingsStore) -> Self {
        Self { store }
    }

    pub fn biometric_enabled(&self) -> bool {
        self.store
            .get(&SettingKey::PrivacyBiometricEnabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    pub fn set_biometric_enabled(&mut self, enabled: bool) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::PrivacyBiometricEnabled,
            SettingValue::Bool(enabled),
        )
    }

    /// Default trust tier for new apps (1=Personal, 2=Family, 3=Institutional, 4=Guest)
    pub fn default_trust_tier(&self) -> u8 {
        self.store
            .get(&SettingKey::PrivacyDefaultTrustTier)
            .and_then(|v| v.as_int())
            .map(|i| i.clamp(1, 4) as u8)
            .unwrap_or(1)
    }

    pub fn set_default_trust_tier(&mut self, tier: u8) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::PrivacyDefaultTrustTier,
            SettingValue::Int(tier.clamp(1, 4) as i64),
        )
    }

    pub fn screen_lock_timeout_secs(&self) -> u64 {
        self.store
            .get(&SettingKey::PrivacyScreenLockTimeout)
            .and_then(|v| v.as_int())
            .map(|i| i.max(0) as u64)
            .unwrap_or(300)
    }

    pub fn set_screen_lock_timeout(&mut self, secs: u64) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::PrivacyScreenLockTimeout,
            SettingValue::Int(secs as i64),
        )
    }
}
