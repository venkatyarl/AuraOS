//! AuraOS Fabric Hub Server
//!
//! Runs on agent-centric hub nodes (Marcus, Sophie, Priya, James).
//! Listens on TCP port 51900, accepts connections from human-centric
//! AuraOS devices, performs handshakes, and routes Invoke calls to
//! installed bundle service layers.
//!
//! Usage: aura-fabric-hub [--bind 0.0.0.0:51900] [--hub-name marcus]

use aura_fabric::protocol::{
    FabricConn, FabricError, FabricMsgType, Frame, HelloAckPayload, HelloPayload,
    InvokeErrPayload, InvokeOkPayload, InvokePayload, StatusPayload, FABRIC_PORT,
};
use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    let bind_addr = args.windows(2)
        .find(|w| w[0] == "--bind")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| format!("0.0.0.0:{FABRIC_PORT}"));

    let hub_name = args.windows(2)
        .find(|w| w[0] == "--hub-name")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| hostname());

    let hub_id = format!("{}-hub", hub_name);

    println!("AuraOS Fabric Hub starting...");
    println!("  Hub:    {hub_name} ({hub_id})");
    println!("  Listen: {bind_addr}");

    let listener = TcpListener::bind(&bind_addr).unwrap_or_else(|e| {
        eprintln!("Failed to bind {bind_addr}: {e}");
        std::process::exit(1);
    });

    let state = Arc::new(HubState {
        hub_id: hub_id.clone(),
        hub_name: hub_name.clone(),
        active_sessions: Mutex::new(0),
        // Phase 1: known bundles are hardcoded; Phase 4: read from /opt/auraos/bundles/
        installed_bundles: vec![
            "com.auraos.system.info".into(),
            "com.auraos.system.files".into(),
        ],
    });

    println!("  Ready — waiting for device connections.\n");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let peer = stream.peer_addr().unwrap_or_else(|_| "?:0".parse().unwrap());
                let state = Arc::clone(&state);
                std::thread::spawn(move || {
                    handle_connection(stream, peer, state);
                });
            }
            Err(e) => log::warn!("Accept error: {e}"),
        }
    }
}

// ── Hub state ─────────────────────────────────────────────────────────────────

struct HubState {
    hub_id: String,
    hub_name: String,
    active_sessions: Mutex<u32>,
    installed_bundles: Vec<String>,
}

impl HubState {
    fn load(&self) -> f32 {
        // Phase 1: return a synthetic load.
        // Phase 4: read from /proc/loadavg and normalize.
        let sessions = *self.active_sessions.lock().unwrap();
        (sessions as f32 / 16.0).min(1.0)
    }
}

// ── Connection handler ────────────────────────────────────────────────────────

fn handle_connection(stream: std::net::TcpStream, peer: SocketAddr, state: Arc<HubState>) {
    stream.set_read_timeout(Some(Duration::from_secs(60))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(10))).ok();

    let mut conn = FabricConn::from_stream(stream);

    // Step 1: Receive Hello
    let (msg_type, req_id, hello): (_, _, HelloPayload) = match conn.recv_json() {
        Ok(v) => v,
        Err(e) => {
            log::warn!("[{peer}] handshake recv error: {e}");
            return;
        }
    };

    if msg_type != FabricMsgType::Hello {
        log::warn!("[{peer}] expected Hello, got {:?}", msg_type);
        return;
    }

    log::info!(
        "[{peer}] Hello from {} ({}) — trust={}, bundles={:?}",
        hello.device_name, hello.device_id, hello.trust_tier, hello.requested_bundles
    );

    // Step 2: Determine which requested bundles we have
    let available: Vec<String> = hello.requested_bundles.iter()
        .filter(|b| state.installed_bundles.contains(b))
        .cloned()
        .collect();

    // Step 3: Send HelloAck
    let ack = HelloAckPayload {
        hub_id: state.hub_id.clone(),
        hub_name: state.hub_name.clone(),
        auraos_version: "0.1.0".into(),
        available_bundles: available,
        load: state.load(),
        accepted: true,
        reject_reason: None,
    };

    if let Err(e) = conn.send_json(FabricMsgType::HelloAck, req_id, &ack) {
        log::warn!("[{peer}] failed to send HelloAck: {e}");
        return;
    }

    // Track session
    *state.active_sessions.lock().unwrap() += 1;
    log::info!("[{peer}] session established with {}", hello.device_name);

    // Step 4: Handle requests
    loop {
        let frame = match conn.recv() {
            Ok(f) => f,
            Err(FabricError::Io(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                log::info!("[{peer}] device disconnected");
                break;
            }
            Err(e) => {
                log::warn!("[{peer}] recv error: {e}");
                break;
            }
        };

        match frame.msg_type {
            FabricMsgType::Invoke => {
                let invoke: InvokePayload = match serde_json::from_slice(&frame.payload) {
                    Ok(v) => v,
                    Err(e) => {
                        log::warn!("[{peer}] bad Invoke payload: {e}");
                        send_err(&mut conn, frame.request_id, "unknown", "unknown", "PARSE_ERROR", &e.to_string());
                        continue;
                    }
                };

                log::info!(
                    "[{peer}] Invoke {}::{} (timeout={}ms)",
                    invoke.bundle_id, invoke.method, invoke.timeout_ms
                );

                match dispatch_invoke(&invoke, &state) {
                    Ok(result) => {
                        let ok = InvokeOkPayload {
                            bundle_id: invoke.bundle_id.clone(),
                            method: invoke.method.clone(),
                            result,
                            exec_ms: 0, // Phase 4: measure actual execution time
                        };
                        conn.send_json(FabricMsgType::InvokeOk, frame.request_id, &ok).ok();
                    }
                    Err((code, msg)) => {
                        send_err(&mut conn, frame.request_id, &invoke.bundle_id, &invoke.method, &code, &msg);
                    }
                }
            }

            FabricMsgType::Goodbye => {
                log::info!("[{peer}] Goodbye from {}", hello.device_name);
                break;
            }

            other => {
                log::warn!("[{peer}] unexpected message type {:?} — ignoring", other);
            }
        }
    }

    *state.active_sessions.lock().unwrap() -= 1;
}

// ── Bundle dispatch ───────────────────────────────────────────────────────────

fn dispatch_invoke(
    invoke: &InvokePayload,
    _state: &HubState,
) -> Result<serde_json::Value, (String, String)> {
    match (invoke.bundle_id.as_str(), invoke.method.as_str()) {
        // Built-in system info bundle
        ("com.auraos.system.info", "hostname") => {
            Ok(serde_json::json!({ "hostname": hostname() }))
        }
        ("com.auraos.system.info", "uptime") => {
            Ok(serde_json::json!({ "uptime_secs": system_uptime_secs() }))
        }
        ("com.auraos.system.info", "load") => {
            Ok(serde_json::json!({ "load_1m": load_avg() }))
        }
        // Unknown bundle or method
        _ => Err((
            "NOT_FOUND".into(),
            format!("bundle {} method {} not found on this hub", invoke.bundle_id, invoke.method),
        )),
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn send_err(
    conn: &mut FabricConn,
    req_id: [u8; 16],
    bundle_id: &str,
    method: &str,
    code: &str,
    message: &str,
) {
    let err = InvokeErrPayload {
        bundle_id: bundle_id.to_string(),
        method: method.to_string(),
        error_code: code.to_string(),
        message: message.to_string(),
    };
    conn.send_json(FabricMsgType::InvokeErr, req_id, &err).ok();
}

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "aura-hub".into())
        .trim()
        .to_string()
}

fn system_uptime_secs() -> u64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|v| v.parse::<f64>().ok()))
        .flatten()
        .map(|f| f as u64)
        .unwrap_or(0)
}

fn load_avg() -> f32 {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|v| v.parse::<f32>().ok()))
        .flatten()
        .unwrap_or(0.0)
}
