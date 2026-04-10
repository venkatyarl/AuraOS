//! AuraOS Init — PID 1 Service Manager
//!
//! Phase 1 (Ubuntu): runs as a regular process, starts AuraOS services
//!                   alongside systemd. Not PID 1 yet.
//! Phase 2 (Ubuntu): replaces systemd as PID 1. Ubuntu kernel only.
//! Phase 4 (AuraOS): runs as PID 1 on the AuraOS kernel. No systemd.
//!
//! Responsibilities:
//! - Start AuraOS services in dependency order
//! - Monitor services, restart on crash
//! - Handle OS signals (shutdown, reboot, suspend)
//! - Manage user session lifecycle

pub mod service;
pub mod supervisor;
pub mod signal;
pub mod boot_sequence;

pub use service::{Service, ServiceState, ServiceConfig};
pub use supervisor::Supervisor;
pub use boot_sequence::BootSequence;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum InitError {
    #[error("Service '{0}' failed to start: {1}")]
    StartFailed(String, String),
    #[error("Service '{0}' crashed (exit code: {1})")]
    ServiceCrashed(String, i32),
    #[error("Dependency '{0}' not satisfied for service '{1}'")]
    DependencyFailed(String, String),
    #[error("IO error: {0}")]
    Io(String),
    #[error("Signal error: {0}")]
    Signal(String),
}
