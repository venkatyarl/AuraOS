//! Service definition and lifecycle

use serde::{Deserialize, Serialize};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use crate::InitError;

/// Current state of a managed service
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServiceState {
    /// Not yet started
    Pending,
    /// Waiting for dependencies
    Waiting,
    /// Starting up
    Starting,
    /// Healthy and running
    Running { pid: u32, started_at: u64 },
    /// Crashed — will be restarted
    Crashed { exit_code: i32, crashed_at: u64 },
    /// Stopped intentionally
    Stopped,
    /// Disabled — will not be started
    Disabled,
}

impl ServiceState {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Stopped | Self::Disabled)
    }
}

/// Restart policy for a service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RestartPolicy {
    /// Never restart
    Never,
    /// Always restart (daemon services)
    Always,
    /// Restart only on failure (non-zero exit)
    OnFailure,
    /// Restart with exponential backoff
    Backoff { max_attempts: u32, base_delay_secs: u64 },
}

/// Configuration for a managed service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    /// Unique service name
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Path to the executable
    pub exec: String,
    /// Command-line arguments
    pub args: Vec<String>,
    /// Environment variables
    pub env: std::collections::HashMap<String, String>,
    /// Services that must be running before this one starts
    pub depends_on: Vec<String>,
    /// Working directory
    pub work_dir: Option<String>,
    /// Restart policy
    pub restart: RestartPolicy,
    /// How long to wait for startup (seconds)
    pub startup_timeout_secs: u64,
    /// Whether this is critical (init panics if it can't start)
    pub critical: bool,
    /// Phase this service belongs to
    pub phase: BootPhase,
}

impl ServiceConfig {
    pub fn new(name: impl Into<String>, exec: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: String::new(),
            exec: exec.into(),
            args: Vec::new(),
            env: std::collections::HashMap::new(),
            depends_on: Vec::new(),
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        }
    }
}

/// Boot phase — services start in phase order
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BootPhase {
    /// Phase 1: filesystem, storage
    Filesystem = 1,
    /// Phase 2: networking
    Network = 2,
    /// Phase 3: core services (session, user, IPC)
    Core = 3,
    /// Phase 4: app services (audio, vision, companion)
    Services = 4,
    /// Phase 5: UI (compositor, shell)
    Ui = 5,
    /// Phase 6: user apps
    Apps = 6,
}

/// A running (or stopped) managed service
pub struct Service {
    pub config: ServiceConfig,
    pub state: ServiceState,
    pub restart_count: u32,
    pub last_restart: Option<Instant>,
    process: Option<Child>,
}

impl Service {
    pub fn new(config: ServiceConfig) -> Self {
        Self {
            config,
            state: ServiceState::Pending,
            restart_count: 0,
            last_restart: None,
            process: None,
        }
    }

    /// Start the service process
    pub fn start(&mut self) -> Result<(), InitError> {
        log::info!("Starting service: {}", self.config.name);
        self.state = ServiceState::Starting;

        let mut cmd = Command::new(&self.config.exec);
        cmd.args(&self.config.args);
        cmd.envs(&self.config.env);

        if let Some(dir) = &self.config.work_dir {
            cmd.current_dir(dir);
        }

        let child = cmd.spawn().map_err(|e| {
            InitError::StartFailed(self.config.name.clone(), e.to_string())
        })?;

        let pid = child.id();
        self.process = Some(child);
        self.state = ServiceState::Running {
            pid,
            started_at: unix_now(),
        };

        log::info!("Service {} started (PID {})", self.config.name, pid);
        Ok(())
    }

    /// Stop the service gracefully
    pub fn stop(&mut self) -> Result<(), InitError> {
        log::info!("Stopping service: {}", self.config.name);
        if let Some(mut child) = self.process.take() {
            // Send SIGTERM
            unsafe {
                libc::kill(child.id() as i32, libc::SIGTERM);
            }
            // Wait up to 5 seconds for graceful shutdown
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    _ => {
                        // Force kill
                        child.kill().ok();
                        break;
                    }
                }
            }
        }
        self.state = ServiceState::Stopped;
        Ok(())
    }

    /// Check if process is still running, update state if crashed
    pub fn check_health(&mut self) {
        if let Some(child) = self.process.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let code = status.code().unwrap_or(-1);
                    log::warn!("Service {} exited with code {}", self.config.name, code);
                    self.process = None;
                    self.state = ServiceState::Crashed {
                        exit_code: code,
                        crashed_at: unix_now(),
                    };
                }
                Ok(None) => {} // Still running
                Err(e) => {
                    log::error!("Failed to check service {}: {}", self.config.name, e);
                }
            }
        }
    }

    /// Whether this service should be restarted based on its policy
    pub fn should_restart(&self) -> bool {
        if !matches!(self.state, ServiceState::Crashed { .. }) {
            return false;
        }

        match &self.config.restart {
            RestartPolicy::Never => false,
            RestartPolicy::Always => true,
            RestartPolicy::OnFailure => {
                matches!(self.state, ServiceState::Crashed { exit_code, .. } if exit_code != 0)
            }
            RestartPolicy::Backoff { max_attempts, .. } => {
                self.restart_count < *max_attempts
            }
        }
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
