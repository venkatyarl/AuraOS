//! AuraOS Settings App
//!
//! System configuration surface. Organized into sections:
//! - Display: brightness, resolution, themes
//! - Privacy: trust tiers, biometric, data access
//! - Fabric: hub configuration, peer trust, sync
//! - Companion: AI assistant preferences
//! - Accessibility: fonts, contrast, voice speed
//! - About: version, update, hardware info

pub mod accessibility;
pub mod companion;
pub mod display;
pub mod fabric;
pub mod privacy;
pub mod store;

pub use store::{SettingKey, SettingValue, SettingsStore, default_settings};
