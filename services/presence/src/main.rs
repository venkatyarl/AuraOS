//! AuraOS Presence Service daemon
//!
//! Polls sensors every 5 seconds, fuses readings, and logs presence transitions.
//! Publishes presence.changed events to aura-bus.
//! Writes current state to /run/auraos/presence.json for services that don't use the bus.

use aura_presence::{presence_actions, PresenceState};
use aura_presence::detector::{read_input_activity, read_camera_availability, read_microphone};
use aura_presence::fusion::PresenceFuser;
use aura_bus::client::OptionalBusClient;
use std::time::Duration;

const STATE_PATH: &str = "/run/auraos/presence.json";
const POLL_INTERVAL: Duration = Duration::from_secs(5);

fn main() {
    env_logger::init();
    println!("AuraOS Presence Service starting...");

    std::fs::create_dir_all("/run/auraos").ok();

    // Connect to bus (optional — works without it)
    let mut bus = OptionalBusClient::connect("aura-presence");
    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    let mut fuser = PresenceFuser::new();
    let mut last_state = PresenceState::unknown();

    report_sensors();
    println!("  Presence service ready. Polling every {}s.", POLL_INTERVAL.as_secs());

    loop {
        std::thread::sleep(POLL_INTERVAL);

        // Collect and fuse sensor readings
        let (kbd, mouse) = read_input_activity();
        let camera = read_camera_availability();
        let mic = read_microphone();
        fuser.ingest(vec![kbd, mouse, camera, mic]);

        let state = fuser.fuse();

        // On state transition — publish event and log
        if state.user != last_state.user || state.privacy != last_state.privacy {
            let actions = presence_actions(&last_state, &state);

            log::info!(
                "Presence: {:?} → {:?} (confidence={:.0}%) sensors={:?}",
                last_state.user, state.user,
                state.confidence * 100.0,
                state.sensors_contributing,
            );

            for action in &actions {
                log::info!("  → {:?}", action);
            }

            // Publish to bus
            bus.publish("presence.changed", serde_json::json!({
                "from": last_state.user.as_str(),
                "to": state.user.as_str(),
                "privacy": format!("{:?}", state.privacy).to_lowercase(),
                "confidence": state.confidence,
                "sensors": state.sensors_contributing.len(),
                "actions": actions.iter().map(|a| format!("{:?}", a)).collect::<Vec<_>>(),
            }));

            last_state = state.clone();
        } else {
            log::debug!(
                "Presence: {:?} (confidence={:.0}%)",
                state.user, state.confidence * 100.0
            );
        }

        write_state(&state);
    }
}

fn report_sensors() {
    let has_camera = std::path::Path::new("/dev/video0").exists()
        || std::path::Path::new("/dev/video1").exists();
    let has_mic = std::path::Path::new("/dev/snd").exists();
    let input_count = std::fs::read_dir("/sys/class/input")
        .map(|entries| entries.filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("event"))
            .count())
        .unwrap_or(0);

    println!("  Sensors:");
    println!("    Camera:    {}", if has_camera { "present" } else { "not found" });
    println!("    Microphone:{}", if has_mic { "present" } else { "not found" });
    println!("    Input:     {} device(s)", input_count);
}

fn write_state(state: &PresenceState) {
    let json = serde_json::json!({
        "presence": state.user.as_str(),
        "privacy": format!("{:?}", state.privacy).to_lowercase(),
        "confidence": state.confidence,
        "since": state.since,
        "sensors": state.sensors_contributing.len(),
    });
    if let Ok(s) = serde_json::to_string(&json) {
        std::fs::write(STATE_PATH, s).ok();
    }
}
