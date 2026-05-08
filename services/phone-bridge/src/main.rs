//! AuraOS Phone Bridge daemon
//!
//! Seamless phone integration — your phone becomes an extension of the OS.
//!
//! Bus subscriptions:
//!   phone.discover      → scan for phones on network/Bluetooth
//!   phone.connect       → connect to a specific phone
//!   phone.disconnect    → disconnect current phone
//!   phone.sync_request  → pull notifications/messages/calls
//!
//! Bus publications:
//!   phone.discovered    → phone found during scan
//!   phone.connected     → successfully connected
//!   phone.disconnected  → connection lost
//!   phone.notification  → incoming notification from phone
//!   phone.call          → incoming call
//!   phone.sms           → incoming SMS
//!   phone.battery       → phone battery level changed
//!   phone.proximity     → phone proximity changed (for user detection)

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_phone_bridge::{
    ConnectedPhone, PhonePlatform, ConnectionType, SignalStrength,
};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Phone Bridge starting...");

    let mut state = PhoneBridgeState {
        connected: None,
        discovered: HashMap::new(),
        last_sync: 0,
    };

    let mut bus = OptionalBusClient::connect("aura-phone-bridge");
    bus.subscribe("phone.discover");
    bus.subscribe("phone.connect");
    bus.subscribe("phone.disconnect");
    bus.subscribe("phone.sync_request");

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!("Phone bridge ready.");

    let mut tick = 0u64;
    loop {
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req { continue; }
            match msg.topic.as_deref() {
                Some("phone.discover") => handle_discover(&mut state, &msg.payload, &mut bus),
                Some("phone.connect") => handle_connect(&mut state, &msg.payload, &mut bus),
                Some("phone.disconnect") => handle_disconnect(&mut state, &mut bus),
                Some("phone.sync_request") => handle_sync(&mut state, &mut bus),
                _ => {}
            }
        }

        // Periodic: check connected phone health, battery, signal
        if tick % 10 == 0 {
            if let Some(ref phone) = state.connected {
                // Mock battery drain and signal changes
                let battery = phone.battery_percent.saturating_sub(if tick % 30 == 0 { 1 } else { 0 });
                bus.publish("phone.battery", serde_json::json!({
                    "phone_id": phone.id,
                    "battery_percent": battery,
                    "charging": tick % 50 == 0, // mock charging state
                }));

                // Publish proximity for user detection
                bus.publish("phone.proximity", serde_json::json!({
                    "phone_id": phone.id,
                    "proximity": "near", // near, far, unknown
                    "rssi_dbm": -45,
                }));
            }
        }

        // Mock incoming notification every ~45 seconds
        if tick % 45 == 0 && tick > 0 && state.connected.is_some() {
            let phone = state.connected.as_ref().unwrap();
            bus.publish("phone.notification", serde_json::json!({
                "phone_id": phone.id,
                "app": "Messages",
                "title": "New message",
                "body": "Mock notification from phone bridge",
                "timestamp": now_secs(),
            }));
        }

        tick += 1;
        if aura_bus::signals::shutdown_requested() {
            log::info!("[phone-bridge] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

struct PhoneBridgeState {
    connected: Option<ConnectedPhone>,
    discovered: HashMap<String, ConnectedPhone>,
    last_sync: u64,
}

fn handle_discover(state: &mut PhoneBridgeState, _payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    log::info!("[phone-bridge] Starting discovery...");

    // Mock discovery — in reality this would scan mDNS, Bluetooth LE, etc.
    let mock_phone = ConnectedPhone {
        id: "phone-001".to_string(),
        name: "Pixel 9".to_string(),
        platform: PhonePlatform::Android,
        model: "Pixel 9".to_string(),
        battery_percent: 78,
        signal_strength: SignalStrength::Good,
        connection: ConnectionType::WiFiDirect,
        capabilities: aura_phone_bridge::PhoneCapabilities {
            sms: true,
            calls: true,
            camera_front: true,
            camera_rear: true,
            gps: true,
            nfc: true,
            bluetooth: true,
            clipboard: true,
            file_transfer: true,
            notifications: true,
            hotspot: true,
            find_my_phone: true,
        },
    };

    state.discovered.insert(mock_phone.id.clone(), mock_phone.clone());
    log::info!("[phone-bridge] Discovered: {} ({:?})", mock_phone.name, mock_phone.platform);

    bus.publish("phone.discovered", serde_json::json!({
        "id": mock_phone.id,
        "name": mock_phone.name,
        "platform": format!("{:?}", mock_phone.platform),
        "model": mock_phone.model,
    }));
}

fn handle_connect(state: &mut PhoneBridgeState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let phone_id = p.get("phone_id").and_then(|v| v.as_str()).unwrap_or_default();

    if let Some(phone) = state.discovered.get(phone_id).cloned() {
        state.connected = Some(phone.clone());
        log::info!("[phone-bridge] Connected to {}", phone.name);
        bus.publish("phone.connected", serde_json::json!({
            "phone_id": phone.id,
            "name": phone.name,
            "platform": format!("{:?}", phone.platform),
        }));
    } else {
        log::warn!("[phone-bridge] Phone {} not discovered — cannot connect", phone_id);
    }
}

fn handle_disconnect(state: &mut PhoneBridgeState, bus: &mut OptionalBusClient) {
    if let Some(ref phone) = state.connected {
        let id = phone.id.clone();
        log::info!("[phone-bridge] Disconnected from {}", phone.name);
        state.connected = None;
        bus.publish("phone.disconnected", serde_json::json!({
            "phone_id": id,
        }));
    }
}

fn handle_sync(state: &mut PhoneBridgeState, bus: &mut OptionalBusClient) {
    let Some(ref phone) = state.connected else {
        log::warn!("[phone-bridge] Sync failed — no phone connected");
        return;
    };

    state.last_sync = now_secs();
    log::info!("[phone-bridge] Synced with {}", phone.name);

    bus.publish("phone.sync_complete", serde_json::json!({
        "phone_id": phone.id,
        "notifications_count": 3,
        "messages_count": 12,
        "calls_missed": 0,
        "timestamp": state.last_sync,
    }));
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
