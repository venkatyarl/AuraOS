//! Runlevel management for AuraOS init
//!
//! Runlevels control which services are active:
//! - `boot`     — minimal services (bus, init, drivers)
//! - `default`  — full user environment (all services)
//! - `recovery` — minimal shell, no graphics
//! - `shutdown` — stopping all services

use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Runlevel {
    Boot,
    Default,
    Recovery,
    Shutdown,
}

impl Runlevel {
    /// Read the target runlevel from kernel cmdline (`aura.runlevel=...`).
    pub fn from_cmdline() -> Self {
        if let Ok(cmdline) = std::fs::read_to_string("/proc/cmdline") {
            for part in cmdline.split_whitespace() {
                if let Some((key, value)) = part.split_once('=') {
                    if key == "aura.runlevel" {
                        return value.parse().unwrap_or(Runlevel::Default);
                    }
                }
            }
        }
        Runlevel::Default
    }

    /// Whether a service should run in this runlevel.
    pub fn accepts(&self, service_runlevel: &Runlevel) -> bool {
        use Runlevel::*;
        match (self, service_runlevel) {
            (Shutdown, _) => false,
            (Boot, Boot) => true,
            (Boot, _) => false,
            (Recovery, Boot | Recovery) => true,
            (Recovery, _) => false,
            (Default, _) => true,
        }
    }
}

impl FromStr for Runlevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "boot" => Ok(Runlevel::Boot),
            "default" => Ok(Runlevel::Default),
            "recovery" => Ok(Runlevel::Recovery),
            "shutdown" => Ok(Runlevel::Shutdown),
            _ => Err(format!("unknown runlevel: {s}")),
        }
    }
}

impl std::fmt::Display for Runlevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Runlevel::Boot => write!(f, "boot"),
            Runlevel::Default => write!(f, "default"),
            Runlevel::Recovery => write!(f, "recovery"),
            Runlevel::Shutdown => write!(f, "shutdown"),
        }
    }
}
