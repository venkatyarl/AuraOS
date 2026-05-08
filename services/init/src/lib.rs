//! AuraOS Init — service manager and PID 1 replacement

pub mod boot_sequence;
pub mod ctl;
pub mod dependency_graph;
pub mod logging;
pub mod runlevel;
pub mod service;
pub mod signal;
pub mod socket_activation;
pub mod supervisor;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum InitError {
    #[error("service start failed: {0} — {1}")]
    StartFailed(String, String),

    #[error("service stop failed: {0} — {1}")]
    StopFailed(String, String),

    #[error("dependency failed: {0} (required by {1})")]
    DependencyFailed(String, String),

    #[error("config read failed: {0} — {1}")]
    ConfigRead(String, String),

    #[error("config parse failed: {0} — {1}")]
    ConfigParse(String, String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("mount error: {0}")]
    Mount(String),

    #[error("reboot error: {0}")]
    Reboot(String),
}
