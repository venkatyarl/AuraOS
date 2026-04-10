//! AuraOS Session Manager daemon
//!
//! Runs as a system service. Manages all user sessions.
//! Listens for switch requests and handles auto-suspend on idle.

use aura_session_manager::{
    SessionEvent, SwitchAnimation,
    manager::{SessionManager, SessionError},
    storage::SessionStorage,
    switch::SwitchCoordinator,
};
use std::sync::mpsc;
use std::time::Duration;

fn main() {
    env_logger::init();

    println!("AuraOS Session Manager starting...");

    let storage = SessionStorage::new("/var/lib/auraos/sessions").unwrap_or_else(|e| {
        log::warn!("Failed to init session storage at /var/lib/auraos/sessions: {e}");
        // Fallback to tmp for Phase 1
        SessionStorage::new("/tmp/auraos-sessions").expect("failed to create tmp session storage")
    });

    let (tx, rx) = mpsc::channel::<SessionEvent>();
    let mut manager = SessionManager::new(tx, 300); // 5-minute idle timeout

    // Restore any hibernated sessions from disk
    for user_id in storage.list_snapshots() {
        if let Ok(snapshot) = storage.restore(&user_id) {
            let session = manager.create_session(&snapshot.user_id, &snapshot.display_name);
            log::info!("Restored hibernated session: {}", user_id);
        }
    }

    // Phase 1: auto-create a default user session for the Aura node
    manager.create_session("aura", "Aura");
    let _ = manager.switch_to("aura", SwitchAnimation::Instant);

    println!("Session manager ready.");

    // Main loop: process events + run idle check every 10s
    let mut tick = 0u64;
    loop {
        // Drain event bus
        while let Ok(event) = rx.try_recv() {
            log::debug!("SessionEvent: {:?}", event);
            // Phase 4: broadcast events over IPC to compositor, companion, etc.
        }

        tick += 1;
        if tick % 10 == 0 {
            manager.check_idle();
        }

        std::thread::sleep(Duration::from_secs(1));
    }
}
