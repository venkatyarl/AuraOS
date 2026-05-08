//! AuraOS Predictive Context Engine daemon
//!
//! Subscribes to window, file, clipboard, presence, shell, workspace, and
//! network events; maintains an in-memory context graph; publishes context
//! changes and handles queries over the Aura bus.

use aura_bus::client::{BusClient, OptionalBusClient};
use aura_bus::protocol::{BusMsg, BusOp};
use aura_context::ContextGraph;
use std::time::{Duration, Instant};

const LOOP_INTERVAL: Duration = Duration::from_millis(100);
const TIME_PUBLISH_INTERVAL: Duration = Duration::from_secs(300); // 5 minutes
const EXPIRE_INTERVAL: Duration = Duration::from_secs(60);

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Context Engine starting...");

    let mut graph = ContextGraph::new();

    let mut bus = OptionalBusClient::connect("aura-context");
    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    // Subscribe to all topics that feed the context graph.
    let topics = [
        "window.focused",
        "file.opened",
        "clipboard.changed",
        "presence.changed",
        "shell.command_executed",
        "workspace.switched",
        "network.changed",
        "context.get",
        "context.query",
    ];
    for topic in &topics {
        bus.subscribe(topic);
    }

    let mut last_time_publish = Instant::now();
    let mut last_expire = Instant::now();

    println!("  Context engine ready. Tracking user activity.");

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-context] SIGTERM received — shutting down gracefully");
            break;
        }

        // Drain all pending bus messages without blocking.
        for msg in bus.drain() {
            handle_message(&mut graph, &msg, &mut bus);
        }

        // Periodically expire old entries based on retention policy.
        if last_expire.elapsed() >= EXPIRE_INTERVAL {
            graph.expire_old();
            last_expire = Instant::now();
        }

        // Every 5 minutes, recompute time context and publish if it changed.
        if last_time_publish.elapsed() >= TIME_PUBLISH_INTERVAL {
            if graph.update_time_context() {
                let payload =
                    serde_json::to_value(graph.time_context()).unwrap_or(serde_json::Value::Null);
                bus.publish("context.time_changed", payload);
            }
            last_time_publish = Instant::now();
        }

        // Publish context.changed whenever the graph has been modified.
        if graph.is_dirty() {
            let payload =
                serde_json::to_value(&graph.snapshot()).unwrap_or(serde_json::Value::Null);
            bus.publish("context.changed", payload);
            graph.clear_dirty();
        }

        std::thread::sleep(LOOP_INTERVAL);
    }
}

/// Process a single bus message.
fn handle_message(graph: &mut ContextGraph, msg: &BusMsg, _bus: &mut OptionalBusClient) {
    match msg.op {
        BusOp::Event | BusOp::Req => {
            if let Some(topic) = msg.topic.as_deref() {
                match topic {
                    "context.get" => {
                        if let Some(ref id) = msg.id {
                            let payload =
                                serde_json::to_value(&graph.snapshot()).unwrap_or_default();
                            send_reply(id, payload);
                        }
                    }
                    "context.query" => {
                        if let Some(ref id) = msg.id {
                            let key = msg
                                .payload
                                .as_ref()
                                .and_then(|p| p.get("key"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let result = graph.query(key);
                            let payload = match result {
                                Some(v) => {
                                    serde_json::json!({"key": key, "value": v})
                                }
                                None => {
                                    serde_json::json!({"key": key, "value": null, "error": "unknown key"})
                                }
                            };
                            send_reply(id, payload);
                        }
                    }
                    _ => {
                        // Feed the event into the context graph.
                        if graph.update_from_event(topic, msg.payload.as_ref()) {
                            // Change will be published at the end of the loop cycle.
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Send a `Rep` message via a temporary bus connection.
fn send_reply(id: &str, payload: serde_json::Value) {
    match BusClient::connect("aura-context") {
        Ok(mut client) => {
            let reply = BusMsg::reply_ok(id, payload);
            if let Err(e) = client.send(&reply) {
                log::warn!("[aura-context] failed to send reply: {}", e);
            }
        }
        Err(_) => {
            log::debug!("[aura-context] bus unavailable — reply dropped");
        }
    }
}
