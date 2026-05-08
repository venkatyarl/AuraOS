//! Fabric settings section

use crate::store::{SettingKey, SettingValue, SettingsStore};

pub struct FabricSettings<'a> {
    store: &'a mut SettingsStore,
}

impl<'a> FabricSettings<'a> {
    pub fn new(store: &'a mut SettingsStore) -> Self {
        Self { store }
    }

    pub fn enabled(&self) -> bool {
        self.store
            .get(&SettingKey::FabricEnabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<(), std::io::Error> {
        self.store
            .set(SettingKey::FabricEnabled, SettingValue::Bool(enabled))
    }

    pub fn auto_connect_hubs(&self) -> bool {
        self.store
            .get(&SettingKey::FabricAutoConnectHubs)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    /// CPU load threshold above which to offload Logic layer to Fabric (0.0–1.0)
    pub fn offload_threshold(&self) -> f64 {
        self.store
            .get(&SettingKey::FabricOffloadThreshold)
            .and_then(|v| v.as_float())
            .unwrap_or(0.7)
    }

    pub fn set_offload_threshold(&mut self, threshold: f64) -> Result<(), std::io::Error> {
        self.store.set(
            SettingKey::FabricOffloadThreshold,
            SettingValue::Float(threshold.clamp(0.0, 1.0)),
        )
    }

    /// List of trusted hub names
    pub fn trusted_hubs(&self) -> Vec<String> {
        self.store
            .get(&SettingKey::FabricTrustedHubs)
            .and_then(|v| {
                if let SettingValue::StringList(l) = v {
                    Some(l.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn add_trusted_hub(&mut self, hub_name: impl Into<String>) -> Result<(), std::io::Error> {
        let mut hubs = self.trusted_hubs();
        let name = hub_name.into();
        if !hubs.contains(&name) {
            hubs.push(name);
        }
        self.store.set(
            SettingKey::FabricTrustedHubs,
            SettingValue::StringList(hubs),
        )
    }
}
