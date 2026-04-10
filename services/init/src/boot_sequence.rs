//! AuraOS boot sequence — defines which services start in which order
//!
//! Phase 1 (Ubuntu/Docker): these run as userspace daemons alongside systemd/sshd
//! Phase 2+: this becomes PID 1, systemd is gone

use crate::service::{ServiceConfig, RestartPolicy, BootPhase};
use crate::supervisor::Supervisor;

const BIN: &str = "/opt/auraos/bin";

/// The canonical AuraOS boot sequence
pub struct BootSequence;

impl BootSequence {
    /// Build the supervisor with the full AuraOS service set
    pub fn build() -> Supervisor {
        let mut sup = Supervisor::new();

        // ── Phase 1: Filesystem ───────────────────────────────────────────────
        // aurafs requires FUSE — not critical in Docker (no /dev/fuse), skipped gracefully
        sup.register(ServiceConfig {
            name: "aurafs".to_string(),
            description: "AuraOS DEFS filesystem (FUSE)".to_string(),
            exec: format!("{BIN}/aurafs"),
            args: vec!["/aurafs".to_string(), "--store".to_string(), "/var/lib/aurafs".to_string()],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,   // non-critical: Docker has no FUSE, real node has it
            phase: BootPhase::Filesystem,
        });

        // ── Phase 2: Network ──────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-network".to_string(),
            description: "AuraOS network service".to_string(),
            exec: format!("{BIN}/aura-network"),
            args: vec![],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Network,
        });

        // ── Phase 3: Core ─────────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-session".to_string(),
            description: "AuraOS session manager".to_string(),
            exec: format!("{BIN}/aura-session"),
            args: vec![],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 10,
            critical: true,
            phase: BootPhase::Core,
        });

        // ── Phase 4: Services ─────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-companion".to_string(),
            description: "AuraOS AI companion".to_string(),
            exec: format!("{BIN}/aura-companion"),
            args: vec!["--agent".to_string()],
            env: Default::default(),
            depends_on: vec!["aura-session".to_string()],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 30,
            critical: false,
            phase: BootPhase::Services,
        });

        sup.register(ServiceConfig {
            name: "aura-fabric-hub".to_string(),
            description: "AuraOS Fabric hub server".to_string(),
            exec: format!("{BIN}/aura-fabric-hub"),
            args: vec![],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        });

        sup.register(ServiceConfig {
            name: "aura-fabric-daemon".to_string(),
            description: "AuraOS Fabric discovery daemon".to_string(),
            exec: format!("{BIN}/aura-fabric-daemon"),
            args: vec![],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        });

        sup
    }
}
