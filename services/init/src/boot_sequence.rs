//! AuraOS boot sequence — loads service definitions from TOML files
//!
//! Phase 1 (Ubuntu/Docker): these run as userspace daemons alongside systemd/sshd
//! Phase 2+: this becomes PID 1, systemd is gone

use crate::dependency_graph::DependencyGraph;
use crate::runlevel::Runlevel;
use crate::service::{ServiceConfig, BootPhase};
use crate::supervisor::Supervisor;
use crate::InitError;
fn service_dir() -> String {
    std::env::var("AURA_SERVICES_DIR")
        .unwrap_or_else(|_| "/opt/auraos/services".to_string())
}

pub struct BootSequence;

impl BootSequence {
    /// Build the supervisor by loading all `.toml` service definitions
    pub fn build() -> Supervisor {
        let mut sup = Supervisor::new();

        // Try to load from TOML files with dependency resolution
        let dir = service_dir();
        match Self::load_with_deps(&mut sup, &dir) {
            Ok(count) if count > 0 => {
                log::info!("Loaded {count} services from {dir}");
            }
            Ok(_) => {
                log::warn!("No service definitions found in {dir}, using built-in defaults");
                Self::register_defaults(&mut sup);
            }
            Err(e) => {
                log::error!("Failed to load service definitions: {e}. Using defaults.");
                Self::register_defaults(&mut sup);
            }
        }

        // Determine runlevel from kernel cmdline
        let runlevel = Runlevel::from_cmdline();
        log::info!("Target runlevel: {runlevel}");
        sup.set_runlevel(runlevel);

        sup
    }

    /// Load all `.toml` files from a directory and build dependency graph
    fn load_with_deps(sup: &mut Supervisor, dir: &str) -> Result<usize, InitError> {
        let graph = DependencyGraph::load_from_dir(dir)?;
        let count = graph.services.len();
        if count > 0 {
            for svc in &graph.services {
                sup.register(svc.clone());
            }
            sup.set_dependency_graph(graph);
        }
        Ok(count)
    }

    /// Built-in fallback services (used when no TOML files exist)
    fn register_defaults(sup: &mut Supervisor) {
        const BIN: &str = "/opt/auraos/bin";

        sup.register(ServiceConfig {
            name: "aura-action-runtime".into(),
            description: "AuraOS Action Runtime".into(),
            exec: format!("{BIN}/aura-action-runtime"),
            restart: crate::service::RestartPolicy::Always,
            critical: true,
            phase: BootPhase::Boot,
            ..ServiceConfig::new("", "")
        });

        sup.register(ServiceConfig {
            name: "aura-bus".into(),
            description: "AuraOS event bus".into(),
            exec: format!("{BIN}/aura-bus"),
            restart: crate::service::RestartPolicy::Always,
            critical: true,
            phase: BootPhase::Boot,
            socket_activation: true,
            ..ServiceConfig::new("", "")
        });

        sup.register(ServiceConfig {
            name: "aura-session".into(),
            description: "AuraOS session manager".into(),
            exec: format!("{BIN}/aura-session"),
            depends_on: vec!["aura-bus".into()],
            restart: crate::service::RestartPolicy::Always,
            critical: true,
            phase: BootPhase::Services,
            ..ServiceConfig::new("", "")
        });

        sup.register(ServiceConfig {
            name: "aura-companion".into(),
            description: "AuraOS AI companion".into(),
            exec: format!("{BIN}/aura-companion"),
            args: vec!["--voice".into()],
            depends_on: vec!["aura-session".into()],
            restart: crate::service::RestartPolicy::OnFailure,
            phase: BootPhase::Apps,
            ..ServiceConfig::new("", "")
        });
    }
}
