//! AuraOS Federated Device Mesh daemon
//!
//! Device discovery (UDP multicast), secure pairing (Ed25519),
//! CRDT state sync, and capability sharing over TCP mesh.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::{BusMsg, BusOp};
use aura_mesh::{
    CapabilityShare, CrdtRegistry, DeviceDiscovery, DiscoveredDevice,
    MeshPayload, MeshSync, PairingEvent, PairingManager,
};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Mesh Service starting...");

    let device_id = uuid::Uuid::new_v4().to_string();
    let device_name = gethostname::gethostname().to_string_lossy().to_string();
    let device_type = std::env::var("AURA_DEVICE_TYPE").unwrap_or_else(|_| "laptop".to_string());
    let capabilities = vec![
        "display".to_string(),
        "camera".to_string(),
        "audio".to_string(),
        "keyboard".to_string(),
    ];
    let auraos_version = env!("CARGO_PKG_VERSION").to_string();

    let discovery = Arc::new(DeviceDiscovery::new(
        device_id.clone(),
        device_name,
        device_type,
        capabilities,
        auraos_version,
    ));
    discovery.start_background();

    let pairing = Arc::new(Mutex::new(
        PairingManager::new(device_id.clone()).expect("failed to initialize pairing"),
    ));

    let sync = Arc::new(
        MeshSync::new(device_id.clone()).expect("failed to start TCP listener"),
    );
    sync.start_listener(Arc::clone(&pairing));

    let registry = Arc::new(CrdtRegistry::new());

    let mut bus = OptionalBusClient::connect("aura-mesh");
    let topics = [
        "clipboard.changed",
        "presence.changed",
        "mesh.pair_request",
        "mesh.capability.request",
        "mesh.devices",
        "mesh.pair_confirm",
        "mesh.capabilities",
    ];
    for topic in &topics {
        bus.subscribe(topic);
    }

    if bus.is_connected() {
        println!("  Bus: connected as aura-mesh");
    } else {
        println!("  Bus: not available (will retry)");
    }
    println!("  Device ID: {}", device_id);
    println!("  Mesh service ready.");

    let mut last_devices: HashMap<String, DiscoveredDevice> = HashMap::new();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-mesh] SIGTERM received — shutting down gracefully");
            break;
        }

        // ── Device discovery changes ──────────────────────────────────────────
        let current = discovery.current_devices();
        for (id, dev) in &current {
            if !last_devices.contains_key(id) {
                log::info!("[mesh] device appeared: {} ({}) @ {:?}", dev.name, id, dev.address);
                let payload = serde_json::to_value(dev).unwrap_or_default();
                bus.publish("mesh.device_appeared", payload);

                // Auto-send key exchange if we initiated pairing with this device
                let pm = pairing.lock().unwrap();
                if pm.is_initiated(id) && !pm.is_pending(id) && !pm.is_trusted(id) {
                    if let Some(addr) = discovery.device_address(id) {
                        let payload = MeshPayload::KeyExchange {
                            public_key: pm.public_key_base64(),
                        };
                        let _ = sync.send_to(&addr, payload, &*pm);
                    }
                }
            }
        }
        for (id, dev) in &last_devices {
            if !current.contains_key(id) {
                log::info!("[mesh] device disappeared: {} ({})", dev.name, id);
                bus.publish(
                    "mesh.device_disappeared",
                    serde_json::json!({"device_id": id}),
                );
            }
        }
        last_devices = current;

        // ── Pairing events ────────────────────────────────────────────────────
        for event in pairing.lock().unwrap().drain_events() {
            match event {
                PairingEvent::CodeReady { device_id: peer_id, code } => {
                    log::info!("[mesh] pair code for {}: {}", peer_id, code);
                    bus.publish(
                        "mesh.pair_code",
                        serde_json::json!({
                            "device_id": peer_id,
                            "code": code,
                        }),
                    );
                }
                PairingEvent::PairingComplete { device_id: peer_id } => {
                    log::info!("[mesh] pairing complete with {}", peer_id);
                    discovery.update_paired_status(&peer_id, true);
                }
            }
        }

        // ── Incoming mesh messages ────────────────────────────────────────────
        for (from, payload) in sync.drain_incoming() {
            match payload {
                MeshPayload::Sync { key, value } => {
                    registry.merge(&key, value);
                    bus.publish(
                        "mesh.synced",
                        serde_json::json!({"key": key, "from": from}),
                    );
                }
                MeshPayload::Clipboard { content } => {
                    bus.publish(
                        "clipboard.changed",
                        serde_json::json!({"content": content, "from": from}),
                    );
                }
                MeshPayload::FileNotify { path } => {
                    bus.publish(
                        "mesh.file_changed",
                        serde_json::json!({"path": path, "from": from}),
                    );
                }
                MeshPayload::NotificationMirror { title, body } => {
                    bus.publish(
                        "mesh.notification",
                        serde_json::json!({"title": title, "body": body, "from": from}),
                    );
                }
                MeshPayload::ContextShare { context } => {
                    bus.publish(
                        "mesh.context_received",
                        serde_json::json!({"context": context, "from": from}),
                    );
                }
                MeshPayload::CapabilityRequest {
                    capability,
                    params,
                    request_id,
                } => {
                    if let Some(topic) = CapabilityShare::capability_to_bus_topic(&capability) {
                        let mut client =
                            aura_bus::client::OptionalBusClient::connect("aura-mesh");
                        if let Some(reply) =
                            client.request(topic, params, Duration::from_secs(5))
                        {
                            let result = reply.payload.unwrap_or_default();
                            if let Some(addr) = discovery.device_address(&from) {
                                let response = MeshPayload::CapabilityResponse {
                                    result,
                                    request_id,
                                };
                                let pm = pairing.lock().unwrap();
                                let _ = sync.send_to(&addr, response, &*pm);
                            }
                        }
                    }
                }
                MeshPayload::CapabilityResponse { result, request_id } => {
                    bus.publish(
                        "mesh.capability.response",
                        serde_json::json!({
                            "result": result,
                            "request_id": request_id,
                            "from": from,
                        }),
                    );
                }
                _ => {}
            }
        }

        // ── Bus messages ──────────────────────────────────────────────────────
        for msg in bus.drain() {
            handle_bus_message(
                &msg,
                &mut bus,
                &discovery,
                &pairing,
                &sync,
                &registry,
                &device_id,
            );
        }

        std::thread::sleep(Duration::from_millis(200));
    }
}

fn handle_bus_message(
    msg: &BusMsg,
    bus: &mut OptionalBusClient,
    discovery: &Arc<DeviceDiscovery>,
    pairing: &Arc<Mutex<PairingManager>>,
    sync: &Arc<MeshSync>,
    registry: &Arc<CrdtRegistry>,
    device_id: &str,
) {
    match msg.op {
        BusOp::Event | BusOp::Req => {
            let topic = msg.topic.as_deref().unwrap_or("unknown");
            match topic {
                "clipboard.changed" => {
                    if let Some(p) = &msg.payload {
                        registry.set("clipboard.latest", p.clone(), device_id);
                        let content = p.get("content").and_then(|v| v.as_str()).unwrap_or("");
                        if !content.is_empty() {
                            let payload = MeshPayload::Clipboard {
                                content: content.to_string(),
                            };
                            broadcast_to_peers(sync, discovery, pairing, payload);
                            bus.publish(
                                "mesh.clipboard_synced",
                                serde_json::json!({"status": "synced"}),
                            );
                        }
                    }
                }
                "presence.changed" => {
                    if let Some(p) = &msg.payload {
                        registry.set("presence.state", p.clone(), device_id);
                        if let Some(value) = registry.get("presence.state") {
                            let payload = MeshPayload::Sync {
                                key: "presence.state".to_string(),
                                value,
                            };
                            broadcast_to_peers(sync, discovery, pairing, payload);
                        }
                    }
                }
                "mesh.pair_request" => {
                    if let Some(p) = &msg.payload {
                        let peer_id =
                            p.get("device_id").and_then(|v| v.as_str()).unwrap_or("");
                        if !peer_id.is_empty() {
                            let pm = pairing.lock().unwrap();
                            pm.initiate_pairing(peer_id);
                            if let Some(addr) = discovery.device_address(peer_id) {
                                let payload = MeshPayload::KeyExchange {
                                    public_key: pm.public_key_base64(),
                                };
                                let _ = sync.send_to(&addr, payload, &*pm);
                            }
                            if let Some(id) = &msg.id {
                                bus.reply_ok(
                                    id,
                                    serde_json::json!({
                                        "status": "initiated",
                                        "device_id": peer_id,
                                    }),
                                );
                            }
                        }
                    }
                }
                "mesh.pair_confirm" => {
                    if let Some(p) = &msg.payload {
                        let peer_id =
                            p.get("device_id").and_then(|v| v.as_str()).unwrap_or("");
                        if !peer_id.is_empty() {
                            let pm = pairing.lock().unwrap();
                            match pm.confirm_pairing(peer_id) {
                                Ok(()) => {
                                    if let Some(addr) = discovery.device_address(peer_id) {
                                        let payload = MeshPayload::PairConfirm;
                                        let _ = sync.send_to(&addr, payload, &*pm);
                                    }
                                    drop(pm);
                                    discovery.update_paired_status(peer_id, true);
                                    if let Some(id) = &msg.id {
                                        bus.reply_ok(
                                            id,
                                            serde_json::json!({
                                                "status": "paired",
                                                "device_id": peer_id,
                                            }),
                                        );
                                    }
                                }
                                Err(e) => {
                                    log::warn!("[mesh] confirm_pairing failed: {}", e);
                                    if let Some(id) = &msg.id {
                                        bus.reply_err(id, format!("{}", e));
                                    }
                                }
                            }
                        }
                    }
                }
                "mesh.capability.request" => {
                    if let Some(p) = &msg.payload {
                        let target =
                            p.get("target_device_id").and_then(|v| v.as_str()).unwrap_or("");
                        let capability =
                            p.get("capability").and_then(|v| v.as_str()).unwrap_or("");
                        if target == device_id {
                            // Local execution
                            if let Some(bus_topic) =
                                CapabilityShare::capability_to_bus_topic(capability)
                            {
                                let params = p.get("params").cloned().unwrap_or_default();
                                if let Some(id) = &msg.id {
                                    let request_id = id.clone();
                                    let topic = bus_topic.to_string();
                                    std::thread::spawn(move || {
                                        let mut client =
                                            aura_bus::client::OptionalBusClient::connect("aura-mesh");
                                        if let Some(reply) = client.request(
                                            &topic,
                                            params,
                                            Duration::from_secs(5),
                                        ) {
                                            if let Some(payload) = reply.payload {
                                                send_reply(&request_id, payload);
                                            } else {
                                                send_reply(
                                                    &request_id,
                                                    serde_json::json!({"error": "no payload"}),
                                                );
                                            }
                                        } else {
                                            send_reply(
                                                &request_id,
                                                serde_json::json!({"error": "timeout"}),
                                            );
                                        }
                                    });
                                }
                            } else if let Some(id) = &msg.id {
                                bus.reply_err(id, "unsupported capability");
                            }
                        } else {
                            // Forward to remote device
                            if let Some(addr) = discovery.device_address(target) {
                                let request_id = msg
                                    .id
                                    .clone()
                                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
                                let payload = MeshPayload::CapabilityRequest {
                                    capability: capability.to_string(),
                                    params: p.get("params").cloned().unwrap_or_default(),
                                    request_id: request_id.clone(),
                                };
                                let pm = pairing.lock().unwrap();
                                let _ = sync.send_to(&addr, payload, &*pm);
                                drop(pm);
                                if let Some(id) = &msg.id {
                                    bus.reply_ok(
                                        id,
                                        serde_json::json!({
                                            "status": "forwarded",
                                            "request_id": request_id,
                                        }),
                                    );
                                }
                            } else if let Some(id) = &msg.id {
                                bus.reply_err(id, "device not found");
                            }
                        }
                    }
                }
                "mesh.devices" => {
                    let devices = discovery.current_devices();
                    let payload = serde_json::json!({ "devices": devices });
                    if let Some(id) = &msg.id {
                        bus.reply_ok(id, payload);
                    }
                }
                "mesh.capabilities" => {
                    let caps: Vec<_> = CapabilityShare::shared_capabilities()
                        .into_iter()
                        .map(|(name, desc)| {
                            serde_json::json!({"name": name, "description": desc})
                        })
                        .collect();
                    let payload = serde_json::json!({ "capabilities": caps });
                    if let Some(id) = &msg.id {
                        bus.reply_ok(id, payload);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

fn broadcast_to_peers(
    sync: &Arc<MeshSync>,
    discovery: &Arc<DeviceDiscovery>,
    pairing: &Arc<Mutex<PairingManager>>,
    payload: MeshPayload,
) {
    let peers = {
        let pm = pairing.lock().unwrap();
        pm.trusted_peer_ids()
    };
    for peer_id in peers {
        if let Some(addr) = discovery.device_address(&peer_id) {
            let pm = pairing.lock().unwrap();
            if let Err(e) = sync.send_to(&addr, payload.clone(), &*pm) {
                log::warn!("[mesh] failed to send to {}: {}", peer_id, e);
            }
        }
    }
}

fn send_reply(id: &str, payload: serde_json::Value) {
    match aura_bus::client::BusClient::connect("aura-mesh") {
        Ok(mut client) => {
            let reply = BusMsg::reply_ok(id, payload);
            if let Err(e) = client.send(&reply) {
                log::warn!("[aura-mesh] failed to send reply: {}", e);
            }
        }
        Err(_) => {
            log::debug!("[aura-mesh] bus unavailable — reply dropped");
        }
    }
}
