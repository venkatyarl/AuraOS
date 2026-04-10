//! AuraOS boot sequence — defines which services start in which order
//!
//! Phase 1 (Ubuntu): these run as userspace daemons alongside systemd
//! Phase 2+: this becomes PID 1, systemd is gone

use crate::service::{ServiceConfig, RestartPolicy, BootPhase};
use crate::supervisor::Supervisor;

/// The canonical AuraOS boot sequence
pub struct BootSequence;

impl BootSequence {
    /// Build the supervisor with the full AuraOS service set
    pub fn build() -> Supervisor {
        let mut sup = Supervisor::new();

        // ── Phase 1: Filesystem ───────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aurafs".to_string(),
            description: "AuraOS DEFS filesystem (FUSE)".to_string(),
            exec: "/usr/local/bin/aurafs".to_string(),
            args: vec!["/aurafs".to_string(), "--store".to_string(), "/var/lib/aurafs".to_string()],
            env: Default::default(),
            depends_on: vec![],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 15,
            critical: true,
            phase: BootPhase::Filesystem,
        });

        // ── Phase 2: Network ──────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-network".to_string(),
            description: "AuraOS network service".to_string(),
            exec: "/usr/local/bin/aura-network".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aurafs".to_string()],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Network,
        });

        // ── Phase 3: Core ─────────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-session".to_string(),
            description: "AuraOS session manager".to_string(),
            exec: "/usr/local/bin/aura-session".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aurafs".to_string()],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 10,
            critical: true,
            phase: BootPhase::Core,
        });

        sup.register(ServiceConfig {
            name: "aura-user".to_string(),
            description: "AuraOS user manager".to_string(),
            exec: "/usr/local/bin/aura-user".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aurafs".to_string(), "aura-session".to_string()],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 10,
            critical: true,
            phase: BootPhase::Core,
        });

        // ── Phase 4: Services ─────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-companion".to_string(),
            description: "AuraOS AI companion (on-device LLM)".to_string(),
            exec: "/usr/local/bin/aura-companion".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aura-session".to_string(), "aura-network".to_string()],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 30,
            critical: false,
            phase: BootPhase::Services,
        });

        sup.register(ServiceConfig {
            name: "aura-fabric".to_string(),
            description: "AuraOS Fabric hub discovery & routing".to_string(),
            exec: "/usr/local/bin/aura-fabric".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aura-network".to_string()],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        });

        sup.register(ServiceConfig {
            name: "aura-audio".to_string(),
            description: "AuraOS audio intelligence service".to_string(),
            exec: "/usr/local/bin/aura-audio".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aura-session".to_string()],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        });

        sup.register(ServiceConfig {
            name: "aura-vision".to_string(),
            description: "AuraOS vision service (face recognition, gestures)".to_string(),
            exec: "/usr/local/bin/aura-vision".to_string(),
            args: vec![],
            env: Default::default(),
            depends_on: vec!["aura-session".to_string()],
            work_dir: None,
            restart: RestartPolicy::OnFailure,
            startup_timeout_secs: 10,
            critical: false,
            phase: BootPhase::Services,
        });

        // ── Phase 5: UI ───────────────────────────────────────────────────────
        sup.register(ServiceConfig {
            name: "aura-compositor".to_string(),
            description: "AuraOS surface compositor (replaces GNOME)".to_string(),
            exec: "/usr/local/bin/aura-compositor".to_string(),
            args: vec![],
            env: std::collections::HashMap::from([
                ("WAYLAND_DISPLAY".to_string(), "wayland-1".to_string()),
            ]),
            depends_on: vec![
                "aura-session".to_string(),
                "aura-user".to_string(),
                "aura-companion".to_string(),
            ],
            work_dir: None,
            restart: RestartPolicy::Always,
            startup_timeout_secs: 15,
            critical: true,
            phase: BootPhase::Ui,
        });

        sup
    }
}
