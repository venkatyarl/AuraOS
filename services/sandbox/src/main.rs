//! AuraOS Sandbox Service
//!
//! Connects as "aura-sandbox" on the bus.
//! Manages isolated environments for agents, filters capabilities,
//! streams audit events, and auto-terminates expired sandboxes.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_sandbox::{SandboxConfig, SandboxManager, SandboxState};
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Sandbox Service starting...");

    let mut manager = SandboxManager::new();
    let mut bus = OptionalBusClient::connect("aura-sandbox");

    bus.subscribe("sandbox.create");
    bus.subscribe("sandbox.start");
    bus.subscribe("sandbox.stop");
    bus.subscribe("sandbox.status");
    bus.subscribe("sandbox.audit");
    bus.subscribe("sandbox.list");
    bus.subscribe("caps.request");
    bus.subscribe("caps.check");

    bus.publish("sandbox.ready", serde_json::json!({ "service": "aura-sandbox" }));
    println!("Sandbox service ready.");

    let mut tick: u64 = 0;
    loop {
        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    let topic = msg.topic.as_deref().unwrap_or("unknown");
                    let id = msg.id.as_deref().unwrap_or("");
                    match topic {
                        "sandbox.create" => {
                            handle_create(&mut manager, &msg.payload, id, &mut bus)
                        }
                        "sandbox.start" => {
                            handle_start(&mut manager, &msg.payload, id, &mut bus)
                        }
                        "sandbox.stop" => {
                            handle_stop(&mut manager, &msg.payload, id, &mut bus)
                        }
                        "sandbox.status" => {
                            handle_status(&mut manager, &msg.payload, id, &mut bus)
                        }
                        "sandbox.audit" => {
                            handle_audit(&mut manager, &msg.payload, id, &mut bus)
                        }
                        "sandbox.list" => handle_list(&mut manager, id, &mut bus),
                        "caps.request" => {
                            handle_cap_request(&mut manager, &msg.payload, &mut bus)
                        }
                        "caps.check" => {
                            handle_cap_check(&mut manager, &msg.payload, &mut bus)
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        tick += 1;

        // Every 5s: check for expired sandboxes
        if tick % 5 == 0 {
            let expired = manager.check_expired();
            for sandbox_id in expired {
                bus.publish("sandbox.stopped", serde_json::json!({
                    "sandbox_id": sandbox_id,
                    "reason": "expired",
                }));
            }
        }

        // Every 30s: heartbeat
        if tick % 30 == 0 {
            let running = manager
                .list()
                .iter()
                .filter(|(_, s)| matches!(s, SandboxState::Running { .. }))
                .count();
            bus.publish("sandbox.status", serde_json::json!({
                "running_sandboxes": running,
            }));
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[sandbox] SIGTERM received — shutting down gracefully");
            for (id, _) in manager.list() {
                let _ = manager.stop(&id);
            }
            break;
        }

        std::thread::sleep(Duration::from_secs(1));
    }
}

// ---------------------------------------------------------------------------
// Request handlers
// ---------------------------------------------------------------------------

fn handle_create(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else {
        bus.reply_err(id, "missing payload");
        return;
    };
    let config: SandboxConfig = match serde_json::from_value(p.clone()) {
        Ok(c) => c,
        Err(e) => {
            bus.reply_err(id, format!("invalid config: {e}"));
            return;
        }
    };
    match manager.create(config.clone()) {
        Ok(sandbox_id) => {
            bus.reply_ok(id, serde_json::json!({ "sandbox_id": sandbox_id }));
            bus.publish("sandbox.created", serde_json::json!({
                "sandbox_id": sandbox_id,
                "name": config.name,
                "agent": config.agent,
            }));
        }
        Err(e) => {
            bus.reply_err(id, e.to_string());
        }
    }
}

fn handle_start(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else {
        bus.reply_err(id, "missing payload");
        return;
    };
    let sandbox_id = p.get("sandbox_id").and_then(|v| v.as_str()).unwrap_or("");
    if sandbox_id.is_empty() {
        bus.reply_err(id, "missing sandbox_id");
        return;
    }
    match manager.start(sandbox_id) {
        Ok(pid) => {
            bus.reply_ok(id, serde_json::json!({ "sandbox_id": sandbox_id, "pid": pid }));
            bus.publish("sandbox.started", serde_json::json!({
                "sandbox_id": sandbox_id,
                "pid": pid,
            }));
        }
        Err(e) => {
            bus.reply_err(id, e.to_string());
        }
    }
}

fn handle_stop(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else {
        bus.reply_err(id, "missing payload");
        return;
    };
    let sandbox_id = p.get("sandbox_id").and_then(|v| v.as_str()).unwrap_or("");
    if sandbox_id.is_empty() {
        bus.reply_err(id, "missing sandbox_id");
        return;
    }
    match manager.stop(sandbox_id) {
        Ok(exit_code) => {
            bus.reply_ok(
                id,
                serde_json::json!({ "sandbox_id": sandbox_id, "exit_code": exit_code }),
            );
            bus.publish("sandbox.stopped", serde_json::json!({
                "sandbox_id": sandbox_id,
                "exit_code": exit_code,
            }));
        }
        Err(e) => {
            bus.reply_err(id, e.to_string());
        }
    }
}

fn handle_status(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let sandbox_id = payload
        .as_ref()
        .and_then(|p| p.get("sandbox_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if sandbox_id.is_empty() {
        bus.reply_err(id, "missing sandbox_id");
        return;
    }
    match manager.status(sandbox_id) {
        Some(state) => {
            let value = serde_json::to_value(&state).unwrap_or_default();
            bus.reply_ok(id, serde_json::json!({ "sandbox_id": sandbox_id, "state": value }));
        }
        None => bus.reply_err(id, "sandbox not found"),
    }
}

fn handle_audit(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let sandbox_id = payload
        .as_ref()
        .and_then(|p| p.get("sandbox_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if sandbox_id.is_empty() {
        bus.reply_err(id, "missing sandbox_id");
        return;
    }
    let limit = payload
        .as_ref()
        .and_then(|p| p.get("limit"))
        .and_then(|v| v.as_u64())
        .unwrap_or(50) as usize;
    match manager.audit(sandbox_id, limit) {
        Ok(entries) => bus.reply_ok(id, serde_json::json!({ "entries": entries })),
        Err(e) => bus.reply_err(id, e.to_string()),
    }
}

fn handle_list(
    manager: &mut SandboxManager,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let list: Vec<serde_json::Value> = manager
        .list()
        .into_iter()
        .map(|(sid, state)| {
            let value = serde_json::to_value(&state).unwrap_or_default();
            serde_json::json!({
                "sandbox_id": sid,
                "state": value,
            })
        })
        .collect();
    bus.reply_ok(id, serde_json::json!({ "sandboxes": list }));
}

// ---------------------------------------------------------------------------
// Capability filtering handlers
// ---------------------------------------------------------------------------

fn handle_cap_request(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let service = p.get("service").and_then(|v| v.as_str()).unwrap_or("");
    if service.is_empty() {
        return;
    }

    let sandbox_id = match manager.find_sandbox_for_agent(service) {
        Some(id) => id,
        None => return, // Not a sandboxed agent — let aura-caps handle normally
    };

    let cap: aura_caps::Capability =
        match p.get("capability").cloned().unwrap_or(serde_json::Value::Null) {
            val => match serde_json::from_value(val) {
                Ok(c) => c,
                Err(e) => {
                    log::warn!("[sandbox] Invalid capability in caps.request from {service}: {e}");
                    return;
                }
            },
        };

    if !manager.is_capability_allowed(&sandbox_id, &cap) {
        log::info!("[sandbox] Auto-denied capability {cap:?} for sandboxed agent {service}");
        manager.log_action(
            &sandbox_id,
            "cap_request_denied",
            &format!("{cap:?}"),
            "denied",
        );
        bus.publish("caps.denied", serde_json::json!({
            "service": service,
            "capability": cap,
            "reason": "sandbox_denied",
            "sandbox_id": sandbox_id,
        }));
        bus.publish("sandbox.action_logged", serde_json::json!({
            "timestamp": aura_bus::protocol::now_secs(),
            "sandbox_id": sandbox_id,
            "action": "cap_request_denied",
            "target": format!("{cap:?}"),
            "result": "denied",
        }));
    } else {
        log::debug!("[sandbox] Allowed capability {cap:?} for sandboxed agent {service}");
        manager.log_action(
            &sandbox_id,
            "cap_request_allowed",
            &format!("{cap:?}"),
            "allowed",
        );
        bus.publish("sandbox.action_logged", serde_json::json!({
            "timestamp": aura_bus::protocol::now_secs(),
            "sandbox_id": sandbox_id,
            "action": "cap_request_allowed",
            "target": format!("{cap:?}"),
            "result": "allowed",
        }));
    }
}

fn handle_cap_check(
    manager: &mut SandboxManager,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let service = p.get("service").and_then(|v| v.as_str()).unwrap_or("");
    let sandbox_id = match manager.find_sandbox_for_agent(service) {
        Some(id) => id,
        None => return,
    };

    let cap: aura_caps::Capability =
        match p.get("capability").cloned().unwrap_or(serde_json::Value::Null) {
            val => match serde_json::from_value(val) {
                Ok(c) => c,
                Err(_) => return,
            },
        };

    match &cap {
        aura_caps::Capability::FsRead { path }
        | aura_caps::Capability::FsWrite { path }
        | aura_caps::Capability::FsExec { path } => {
            let allowed = manager.is_path_allowed(&sandbox_id, path);
            let result = if allowed { "allowed" } else { "denied" };
            manager.log_action(&sandbox_id, "file_access", path, result);
            if manager
                .config(&sandbox_id)
                .map(|c| c.audit_policy.log_file_access)
                .unwrap_or(true)
            {
                bus.publish("sandbox.action_logged", serde_json::json!({
                    "timestamp": aura_bus::protocol::now_secs(),
                    "sandbox_id": sandbox_id,
                    "action": "file_access",
                    "target": path,
                    "result": result,
                }));
            }
        }
        aura_caps::Capability::Network { domains } => {
            let allowed = domains
                .iter()
                .all(|d| manager.is_network_allowed(&sandbox_id, d));
            let result = if allowed { "allowed" } else { "denied" };
            manager.log_action(&sandbox_id, "network_access", &format!("{domains:?}"), result);
            if manager
                .config(&sandbox_id)
                .map(|c| c.audit_policy.log_network_access)
                .unwrap_or(true)
            {
                bus.publish("sandbox.action_logged", serde_json::json!({
                    "timestamp": aura_bus::protocol::now_secs(),
                    "sandbox_id": sandbox_id,
                    "action": "network_access",
                    "target": domains,
                    "result": result,
                }));
            }
        }
        _ => {}
    }
}
