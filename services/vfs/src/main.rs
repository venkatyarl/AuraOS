//! AuraOS Virtual Filesystem Service
//!
//! Manages a unified namespace over multiple backends:
//!   /home    → User home directories (OpenZFS dataset)
//!   /tmp     → tmpfs (in-memory)
//!   /proc    → procfs (process info)
//!
//! On session.switched events, logs which user's file namespace is active.

use aura_services_vfs::VfsService;
use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::time::Duration;

fn main() {
    env_logger::init();
    println!("AuraOS VFS starting...");

    let _vfs = VfsService::new();

    // Report mount points
    println!("  Mount points:");
    println!("    /home    → User home directories (ZFS)");
    println!("    /tmp     → tmpfs");
    println!("    /proc    → procfs");

    // Connect to bus
    let mut bus = OptionalBusClient::connect("aura-vfs");
    bus.subscribe("session.switched");
    bus.subscribe("presence.changed");
    bus.publish("vfs.ready", serde_json::json!({
        "mounts": ["/home", "/tmp", "/proc"]
    }));

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!("  VFS ready.");

    loop {
        std::thread::sleep(Duration::from_secs(5));

        for msg in bus.drain() {
            if msg.op != BusOp::Event { continue; }
            match msg.topic.as_deref() {
                Some("session.switched") => {
                    let user = msg.payload.as_ref()
                        .and_then(|p| p["user"].as_str())
                        .unwrap_or("unknown");
                    log::info!("[vfs] Session switched to '{}' — namespace active", user);
                }
                Some("presence.changed") => {
                    let to = msg.payload.as_ref()
                        .and_then(|p| p["to"].as_str())
                        .unwrap_or("unknown");
                    log::debug!("[vfs] Presence: {}", to);
                }
                _ => {}
            }
        }
    }
}
