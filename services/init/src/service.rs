//! Service definition and lifecycle

use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use crate::runlevel::Runlevel;
use crate::InitError;

/// Current state of a managed service
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceState {
    Starting,
    Running { pid: u32, started_at: u64 },
    Stopping,
    Stopped,
    Failed { exit_code: i32, failed_at: u64 },
    Restarting,
}

impl ServiceState {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Stopped | Self::Failed { .. })
    }
    pub fn is_starting_or_restarting(&self) -> bool {
        matches!(self, Self::Starting | Self::Restarting)
    }
}

/// Restart policy for a service
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestartPolicy {
    Never,
    Always,
    OnFailure,
}

/// Configuration for a managed service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    pub description: String,
    pub exec: String,
    pub args: Vec<String>,
    #[serde(default)]
    pub env: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    pub work_dir: Option<String>,
    #[serde(default = "default_restart")]
    pub restart: RestartPolicy,
    #[serde(default = "default_timeout")]
    pub startup_timeout_secs: u64,
    #[serde(default)]
    pub critical: bool,
    #[serde(default = "default_phase")]
    pub phase: BootPhase,
    #[serde(default)]
    pub socket_activation: bool,
    #[serde(default = "default_runlevel")]
    pub runlevel: Runlevel,
}

fn default_restart() -> RestartPolicy { RestartPolicy::OnFailure }
fn default_timeout() -> u64 { 10 }
fn default_phase() -> BootPhase { BootPhase::Services }
fn default_runlevel() -> Runlevel { Runlevel::Default }

impl ServiceConfig {
    pub fn from_toml(path: &std::path::Path) -> Result<Self, InitError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| InitError::ConfigRead(path.display().to_string(), e.to_string()))?;
        toml::from_str(&text)
            .map_err(|e| InitError::ConfigParse(path.display().to_string(), e.to_string()))
    }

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
            socket_activation: false,
            runlevel: Runlevel::Default,
        }
    }
}

/// Boot phase — services start in phase order
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootPhase {
    Boot = 1,
    Drivers = 2,
    Services = 3,
    Apps = 4,
}

/// A running (or stopped) managed service
pub struct Service {
    pub config: ServiceConfig,
    pub state: ServiceState,
    pub restart_count: u32,
    pub consecutive_failures: u32,
    pub last_restart: Option<Instant>,
    pub last_exit_code: Option<i32>,
    process: Option<Child>,
    log_dir: std::path::PathBuf,
}

impl Service {
    pub fn new(config: ServiceConfig) -> Self {
        let log_dir = std::path::PathBuf::from("/var/log/auraos");
        let _ = std::fs::create_dir_all(&log_dir);
        Self {
            config,
            state: ServiceState::Stopped,
            restart_count: 0,
            consecutive_failures: 0,
            last_restart: None,
            last_exit_code: None,
            process: None,
            log_dir,
        }
    }

    pub fn start(&mut self) -> Result<(), InitError> {
        log::info!("Starting service: {}", self.config.name);
        self.state = ServiceState::Starting;

        let log_path = self.log_dir.join(format!("{}.log", self.config.name));
        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| InitError::StartFailed(self.config.name.clone(), format!("log open: {e}")))?;

        let mut cmd = Command::new(&self.config.exec);
        cmd.args(&self.config.args);
        cmd.envs(&self.config.env);
        cmd.stdout(Stdio::from(log_file.try_clone().map_err(|e| InitError::StartFailed(self.config.name.clone(), e.to_string()))?));
        cmd.stderr(Stdio::from(log_file));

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
        self.last_restart = Some(Instant::now());

        log::info!("Service {} started (PID {})", self.config.name, pid);
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), InitError> {
        log::info!("Stopping service: {}", self.config.name);
        self.state = ServiceState::Stopping;
        if let Some(mut child) = self.process.take() {
            unsafe {
                libc::kill(child.id() as i32, libc::SIGTERM);
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    _ => {
                        child.kill().ok();
                        break;
                    }
                }
            }
        }
        self.state = ServiceState::Stopped;
        Ok(())
    }

    /// Check if the child process is still alive.
    pub fn check_health(&mut self) {
        if let Some(child) = self.process.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let code = status.code().unwrap_or(-1);
                    log::warn!("Service {} exited with code {}", self.config.name, code);
                    self.process = None;
                    self.last_exit_code = Some(code);
                    self.consecutive_failures += 1;
                    self.state = ServiceState::Failed {
                        exit_code: code,
                        failed_at: unix_now(),
                    };
                }
                Ok(None) => {
                    // Still running — reset consecutive failures on success
                    self.consecutive_failures = 0;
                }
                Err(e) => {
                    log::error!("Failed to check service {}: {}", self.config.name, e);
                }
            }
        }
    }

    pub fn should_restart(&self) -> bool {
        if !matches!(self.state, ServiceState::Failed { .. }) {
            return false;
        }
        match &self.config.restart {
            RestartPolicy::Never => false,
            RestartPolicy::Always => true,
            RestartPolicy::OnFailure => {
                matches!(self.state, ServiceState::Failed { exit_code, .. } if exit_code != 0)
            }
        }
    }

    /// Compute the next backoff delay based on consecutive failures.
    pub fn backoff_delay(&self) -> Duration {
        let shift = self.consecutive_failures.saturating_sub(1).min(4) as u32;
        let base = 1u64.wrapping_shl(shift);
        Duration::from_secs(base.min(30).max(1))
    }

    pub fn uptime_secs(&self) -> Option<u64> {
        match &self.state {
            ServiceState::Running { started_at, .. } => {
                Some(unix_now().saturating_sub(*started_at))
            }
            _ => None,
        }
    }

    pub fn pid(&self) -> Option<u32> {
        match &self.state {
            ServiceState::Running { pid, .. } => Some(*pid),
            _ => None,
        }
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
