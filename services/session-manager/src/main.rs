//! AuraOS Session Manager daemon
//!
//! Manages user sessions and responds to presence events from aura-bus.
//!
//! Bus subscriptions:
//!   presence.changed  → suspend/resume sessions based on who's at the computer
//!   user.recognized   → switch to the recognized user's session
//!
//! Bus publications:
//!   session.switched   → when active session changes
//!   session.suspended  → when a session is suspended
//!   session.resumed    → when a session is resumed

use aura_session_manager::{
    SessionEvent, SwitchAnimation,
    manager::SessionManager,
    storage::SessionStorage,
};
use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::sync::mpsc;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Session Manager starting...");

    let storage = SessionStorage::new("/var/lib/auraos/sessions")
        .or_else(|e| {
            log::warn!("Failed to init session storage at /var/lib/auraos/sessions: {e}");
            SessionStorage::new("/tmp/auraos-sessions")
        })
        .or_else(|e| {
            log::warn!("Failed to init session storage at /tmp/auraos-sessions: {e}");
            let tmp = std::env::temp_dir().join(format!("auraos-sessions-{}", std::process::id()));
            SessionStorage::new(&tmp)
        })
        .unwrap_or_else(|e| {
            log::error!("All session storage fallbacks failed: {e}. Running without session persistence.");
            // Use /tmp as last resort — create_dir_all may succeed even if we can't write files
            SessionStorage::new_unchecked(std::env::temp_dir())
        });

    let (tx, rx) = mpsc::channel::<SessionEvent>();
    let mut manager = SessionManager::new(tx, 300);

    // Restore hibernated sessions
    for user_id in storage.list_snapshots() {
        if let Ok(snapshot) = storage.restore(&user_id) {
            manager.create_session(&snapshot.user_id, &snapshot.display_name);
            log::info!("Restored session: {}", user_id);
        }
    }

    // Default session for the Aura node owner
    manager.create_session("aura", "Aura");
    let _ = manager.switch_to("aura", SwitchAnimation::Instant);

    // Connect to bus and subscribe to relevant events
    let mut bus = OptionalBusClient::connect("aura-session");
    bus.subscribe("presence.changed");
    bus.subscribe("user.recognized");

    if bus.is_connected() {
        println!("  Bus: connected (subscribed to presence.changed, user.recognized)");
    } else {
        println!("  Bus: not available");
    }

    println!("Session manager ready.");

    let mut tick = 0u64;
    loop {
        // Process internal session events
        while let Ok(event) = rx.try_recv() {
            log::debug!("SessionEvent: {:?}", event);
            // Publish session events to bus
            match &event {
                SessionEvent::Activated { user_id, from_user } => {
                    bus.publish("session.switched", serde_json::json!({
                        "user": user_id,
                        "from": from_user,
                    }));
                }
                SessionEvent::Suspended { user_id, .. } => {
                    bus.publish("session.suspended", serde_json::json!({
                        "user": user_id,
                    }));
                }
                _ => {}
            }
        }

        // Process bus events
        for msg in bus.drain() {
            if msg.op != BusOp::Event { continue; }

            match msg.topic.as_deref() {
                Some("presence.changed") => {
                    handle_presence_changed(&mut manager, &msg.payload);
                }
                Some("user.recognized") => {
                    handle_user_recognized(&mut manager, &msg.payload);
                }
                _ => {}
            }
        }

        tick += 1;
        if tick % 10 == 0 {
            manager.check_idle();
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[session-manager] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Handle presence.changed — suspend session when user leaves
fn handle_presence_changed(manager: &mut SessionManager, payload: &Option<serde_json::Value>) {
    let Some(p) = payload else { return };

    let to = p.get("to").and_then(|v| v.as_str()).unwrap_or("unknown");

    match to {
        "away" | "sleeping" => {
            // User has left — suspend active session
            if let Some(active) = manager.active_user() {
                log::info!("[session] Presence → {} — suspending session for '{}'", to, active);
                manager.suspend_active();
            }
        }
        "active" => {
            // User returned — resume their session (face recognition will
            // send user.recognized with the specific user; this is a fallback)
            log::info!("[session] Presence → active");
        }
        _ => {}
    }
}

/// Handle user.recognized — switch to the recognized user's session
fn handle_user_recognized(manager: &mut SessionManager, payload: &Option<serde_json::Value>) {
    let Some(p) = payload else { return };

    let user_id = p.get("user_id").and_then(|v| v.as_str()).unwrap_or_default();
    let method = p.get("method").and_then(|v| v.as_str()).unwrap_or("unknown");
    let confidence = p.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.0);

    if user_id.is_empty() || confidence < 0.7 {
        log::debug!("[session] Recognition too low confidence ({:.0}%) — ignoring", confidence * 100.0);
        return;
    }

    log::info!("[session] Recognized '{}' via {} ({:.0}%) — switching session",
        user_id, method, confidence * 100.0);

    // Create session if it doesn't exist yet
    if !manager.has_session(user_id) {
        manager.create_session(user_id, user_id);
    }

    match manager.switch_to(user_id, SwitchAnimation::Crossfade) {
        Ok(_) => log::info!("[session] Switched to '{}'", user_id),
        Err(e) => log::warn!("[session] Switch to '{}' failed: {:?}", user_id, e),
    }
}
