//! Service supervisor — starts, monitors, and restarts services

use std::collections::HashMap;
use std::time::{Duration, Instant};
use crate::service::{Service, ServiceConfig, ServiceState, BootPhase};
use crate::InitError;

pub struct Supervisor {
    services: HashMap<String, Service>,
}

impl Supervisor {
    pub fn new() -> Self {
        Self { services: HashMap::new() }
    }

    /// Register a service
    pub fn register(&mut self, config: ServiceConfig) {
        let name = config.name.clone();
        self.services.insert(name, Service::new(config));
    }

    /// Start all services in boot phase order, respecting dependencies
    pub fn start_all(&mut self) -> Result<(), InitError> {
        let mut phases = vec![
            BootPhase::Filesystem,
            BootPhase::Network,
            BootPhase::Core,
            BootPhase::Services,
            BootPhase::Ui,
            BootPhase::Apps,
        ];

        for phase in phases {
            self.start_phase(phase)?;
        }
        Ok(())
    }

    /// Start all services in a given phase
    fn start_phase(&mut self, phase: BootPhase) -> Result<(), InitError> {
        let names_in_phase: Vec<String> = self.services
            .values()
            .filter(|s| s.config.phase == phase)
            .map(|s| s.config.name.clone())
            .collect();

        log::info!("Boot phase {:?}: starting {} services", phase, names_in_phase.len());

        for name in names_in_phase {
            self.start_service_with_deps(&name)?;
        }

        Ok(())
    }

    /// Start a service, ensuring its dependencies are running first
    fn start_service_with_deps(&mut self, name: &str) -> Result<(), InitError> {
        let deps: Vec<String> = self.services
            .get(name)
            .map(|s| s.config.depends_on.clone())
            .unwrap_or_default();

        for dep in deps {
            if !self.is_running(&dep) {
                self.start_service_with_deps(&dep)?;

                // Wait for dep to be healthy
                let deadline = Instant::now() + Duration::from_secs(10);
                loop {
                    if self.is_running(&dep) { break; }
                    if Instant::now() > deadline {
                        return Err(InitError::DependencyFailed(dep, name.to_string()));
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }

        if let Some(svc) = self.services.get_mut(name) {
            if !svc.state.is_running() {
                let critical = svc.config.critical;
                match svc.start() {
                    Ok(_) => {}
                    Err(e) if critical => {
                        return Err(e);
                    }
                    Err(e) => {
                        log::warn!(
                            "Non-critical service '{}' failed to start (skipping): {}",
                            name, e
                        );
                    }
                }
            }
        }

        Ok(())
    }

    /// Main supervision loop — call this after start_all()
    pub fn supervise(&mut self) {
        log::info!("Supervisor entering main loop");
        loop {
            self.check_all();
            self.restart_crashed();
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// Check health of all services
    fn check_all(&mut self) {
        for svc in self.services.values_mut() {
            svc.check_health();
        }
    }

    /// Restart any services that should be restarted
    fn restart_crashed(&mut self) {
        let to_restart: Vec<String> = self.services
            .values()
            .filter(|s| s.should_restart())
            .map(|s| s.config.name.clone())
            .collect();

        for name in to_restart {
            if let Some(svc) = self.services.get_mut(&name) {
                log::warn!("Restarting crashed service: {name}");
                svc.restart_count += 1;
                svc.last_restart = Some(Instant::now());
                if let Err(e) = svc.start() {
                    log::error!("Failed to restart {name}: {e}");
                    if svc.config.critical {
                        log::error!("CRITICAL service {name} failed — system halt");
                        std::process::exit(1);
                    }
                }
            }
        }
    }

    /// Whether a named service is currently running
    pub fn is_running(&self, name: &str) -> bool {
        self.services.get(name).map(|s| s.state.is_running()).unwrap_or(false)
    }

    /// Stop all services gracefully (for shutdown/reboot)
    pub fn stop_all(&mut self) {
        log::info!("Stopping all services...");
        let names: Vec<String> = self.services.keys().cloned().collect();
        for name in names.iter().rev() {
            if let Some(svc) = self.services.get_mut(name) {
                svc.stop().ok();
            }
        }
    }

    /// Get status summary
    pub fn status(&self) -> SupervisorStatus {
        let running = self.services.values().filter(|s| s.state.is_running()).count();
        let crashed = self.services.values()
            .filter(|s| matches!(s.state, ServiceState::Crashed { .. })).count();
        SupervisorStatus {
            total: self.services.len(),
            running,
            crashed,
            stopped: self.services.len() - running - crashed,
        }
    }
}

impl Default for Supervisor {
    fn default() -> Self { Self::new() }
}

#[derive(Debug)]
pub struct SupervisorStatus {
    pub total: usize,
    pub running: usize,
    pub crashed: usize,
    pub stopped: usize,
}
