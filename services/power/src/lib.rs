//! AuraOS Power Management
//!
//! Replaces systemd-logind and UPower on AuraOS.
//! Monitors battery, thermal, backlight, AC adapter, and lid state.
//! Publishes events to the bus so the shell and companion can react.

pub mod battery;
pub mod backlight;
pub mod thermal;
pub mod profiles;
pub mod ac_adapter;
pub mod lid;

pub use battery::{Battery, BatteryStatus};
pub use backlight::Backlight;
pub use thermal::{ThermalZone, ThermalStatus};
pub use profiles::{PowerProfile, PowerProfileManager};
pub use ac_adapter::{AcAdapter, AcStatus};
pub use lid::{LidSwitch, LidState};
