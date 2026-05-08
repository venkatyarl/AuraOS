//! Service supervisor — starts, monitors, and restarts services

use std::collections::HashMap;
use std::time::{Duration, Instant};
use crate::dependency_graph::DependencyGraph;
use crate::runlevel::Runlevel;
use crate::service::{Service, ServiceConfig, ServiceState, BootPhase};
use crate::socket_activation::SocketActivation;
use crate::InitError;

pub struct Supervisor {
    services: HashMap<String, Service>,
    socket_activation: SocketActivation,
    runlevel: Runlevel,
    dependency_graph: Option<DependencyGraph>,
    /// Services that are socket-activated and not yet started.
    pending_socket_activation: Vec<String>,
}

impl Supervisor {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
            socket_activation: SocketActivation::new(),
            runlevel: Runlevel::Default,
            dependency_graph: None,
            pending_socket_activation: Vec::new(),
        }
    }

    pub fn set_runlevel(&mut self, runlevel: Runlevel) {
        self.runlevel = runlevel;
    }

    pub fn runlevel(&self) -> Runlevel {
        self.runlevel.clone()
    }

    pub fn set_dependency_graph(&mut self, graph: DependencyGraph) {
        self.dependency_graph = Some(graph);
    }

    /// Register a service
    pub fn register(&mut self, config: ServiceConfig) {
        let name = config.name.clone();
        if config.socket_activation {
            let socket_path = format!("/run/auraos/{}.sock", name);
            if let Err(e) = self.socket_activation.register(&name, &socket_path) {
                log::error!("Failed to bind socket for {}: {}", name, e);
            } else {
                self.pending_socket_activation.push(name.clone());
            }
        }
        self.services.insert(name.clone(), Service::new(config));
    }

    /// Start all services in boot phase order, respecting dependencies and runlevel.
    pub fn start_all(&mut self) -> Result<(), InitError> {
        let ordered: Vec<String> = if let Some(ref graph) = self.dependency_graph {
            graph.ordered_services().iter().map(|s| s.name.clone()).collect()
        } else {
            let phases = vec![
                BootPhase::Boot,
                BootPhase::Drivers,
                BootPhase::Services,
                BootPhase::Apps,
            ];
            let mut names = Vec::new();
            for phase in phases {
                for svc in self.services.values() {
                    if svc.config.phase == phase {
                        names.push(svc.config.name.clone());
                    }
                }
            }
            names
        };

        for name in ordered {
            self.start_service_with_deps(&name)?;
        }
        Ok(())
    }

    /// Start a service, ensuring its dependencies are running first.
    pub fn start_service_with_deps(&mut self, name: &str) -> Result<(), InitError> {
        if !self.services.contains_key(name) {
            return Ok(());
        }

        let deps: Vec<String> = self.services
            .get(name)
            .map(|s| s.config.depends_on.clone())
            .unwrap_or_default();

        for dep in deps {
            if !self.is_running(&dep) {
                self.start_service_with_deps(&dep)?;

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
            if !self.runlevel.accepts(&svc.config.runlevel) {
                log::debug!("Skipping {} — not in runlevel {:?}", name, self.runlevel);
                return Ok(());
            }
            if svc.config.socket_activation {
                log::debug!("Service {} is socket-activated, deferring start", name);
                return Ok(());
            }
            if !svc.state.is_running() && !svc.state.is_starting_or_restarting() {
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

    /// Start a socket-activated service by name.
    pub fn start_socket_activated(&mut self, name: &str) -> Result<(), InitError> {
        if let Some(svc) = self.services.get_mut(name) {
            if svc.config.socket_activation && !svc.state.is_running() {
                log::info!("Socket activation: starting {}", name);
                return svc.start();
            }
        }
        Ok(())
    }

    /// Main supervision loop — call this after start_all()
    pub fn supervise(&mut self) {
        log::info!("Supervisor entering main loop");
        let mut last_health_check = Instant::now();
        loop {
            // Health checks every 2 seconds
            if last_health_check.elapsed() >= Duration::from_secs(2) {
                self.check_all();
                self.restart_crashed();
                last_health_check = Instant::now();
            }

            // Check for incoming socket activation connections
            if let Some(name) = self.socket_activation.check_incoming() {
                if let Err(e) = self.start_socket_activated(&name) {
                    log::error!("Failed to socket-start {}: {}", name, e);
                }
            }

            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Single tick of supervision (for use in external loops).
    pub fn tick(&mut self) {
        self.check_all();
        self.restart_crashed();

        if let Some(name) = self.socket_activation.check_incoming() {
            if let Err(e) = self.start_socket_activated(&name) {
                log::error!("Failed to socket-start {}: {}", name, e);
            }
        }
    }

    /// Check health of all services
    fn check_all(&mut self) {
        for svc in self.services.values_mut() {
            svc.check_health();
        }
    }

    /// Restart any services that should be restarted, with exponential backoff.
    fn restart_crashed(&mut self) {
        let now = Instant::now();
        let to_restart: Vec<String> = self.services
            .values()
            .filter(|s| {
                if !s.should_restart() {
                    return false;
                }
                // Respect backoff delay
                if let Some(last) = s.last_restart {
                    let delay = s.backoff_delay();
                    now.duration_since(last) >= delay
                } else {
                    true
                }
            })
            .map(|s| s.config.name.clone())
            .collect();

        for name in to_restart {
            if let Some(svc) = self.services.get_mut(&name) {
                log::warn!("Restarting crashed service: {name} (backoff: {:?})", svc.backoff_delay());
                svc.restart_count += 1;
                svc.last_restart = Some(Instant::now());
                svc.state = ServiceState::Restarting;

                if svc.consecutive_failures >= 5 && svc.config.critical {
                    log::error!("CRITICAL service {name} failed repeatedly ({} times) — triggering system recovery", svc.consecutive_failures);
                    self.trigger_recovery();
                    return;
                }

                if let Err(e) = svc.start() {
                    log::error!("Failed to restart {name}: {e}");
                    svc.state = ServiceState::Failed { exit_code: -1, failed_at: unix_now() };
                    if svc.config.critical {
                        log::error!("CRITICAL service {name} failed — system halt");
                        std::process::exit(1);
                    }
                }
            }
        }
    }

    fn trigger_recovery(&mut self) {
        log::error!("Initiating system recovery due to critical service failure");
        self.runlevel = Runlevel::Recovery;
        // In a real system, this would reboot into recovery mode.
        // For now, stop all non-critical services and keep core ones.
        let names: Vec<String> = self.services.keys().cloned().collect();
        for name in names.iter().rev() {
            if let Some(svc) = self.services.get(name) {
                if !svc.config.critical {
                    if let Some(svc) = self.services.get_mut(name) {
                        svc.stop().ok();
                    }
                }
            }
        }
    }

    /// Whether a named service is currently running
    pub fn is_running(&self, name: &str) -> bool {
        self.services.get(name).map(|s| s.state.is_running()).unwrap_or(false)
    }

    /// Get mutable reference to a service
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Service> {
        self.services.get_mut(name)
    }

    /// Get immutable reference to a service
    pub fn get(&self, name: &str) -> Option<&Service> {
        self.services.get(name)
    }

    /// Stop all services gracefully (for shutdown/reboot)
    pub fn stop_all(&mut self) {
        log::info!("Stopping all services...");
        let names: Vec<String> = if let Some(ref graph) = self.dependency_graph {
            graph.reverse_order()
        } else {
            let mut n: Vec<String> = self.services.keys().cloned().collect();
            n.reverse();
            n
        };
        for name in names {
            if let Some(svc) = self.services.get_mut(&name) {
                svc.stop().ok();
            }
        }
    }

    /// Stop a specific service
    pub fn stop_service(&mut self, name: &str) -> Result<(), InitError> {
        if let Some(svc) = self.services.get_mut(name) {
            svc.stop()
        } else {
            Err(InitError::StopFailed(name.to_string(), "not found".into()))
        }
    }

    /// Get status summary
    pub fn status(&self) -> SupervisorStatus {
        let running = self.services.values().filter(|s| s.state.is_running()).count();
        let failed = self.services.values()
            .filter(|s| matches!(s.state, ServiceState::Failed { .. })).count();
        SupervisorStatus {
            total: self.services.len(),
            running,
            failed,
            stopped: self.services.len() - running - failed,
        }
    }

    /// Get detailed status for all services
    pub fn service_statuses(&self) -> Vec<ServiceStatus> {
        self.services.values().map(|s| ServiceStatus {
            name: s.config.name.clone(),
            state: s.state.clone(),
            pid: s.pid(),
            uptime_secs: s.uptime_secs(),
            restart_count: s.restart_count,
            consecutive_failures: s.consecutive_failures,
            critical: s.config.critical,
        }).collect()
    }
}

impl Default for Supervisor {
    fn default() -> Self { Self::new() }
}

#[derive(Debug)]
pub struct SupervisorStatus {
    pub total: usize,
    pub running: usize,
    pub failed: usize,
    pub stopped: usize,
}

#[derive(Debug, Clone)]
pub struct ServiceStatus {
    pub name: String,
    pub state: ServiceState,
    pub pid: Option<u32>,
    pub uptime_secs: Option<u64>,
    pub restart_count: u32,
    pub consecutive_failures: u32,
    pub critical: bool,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
