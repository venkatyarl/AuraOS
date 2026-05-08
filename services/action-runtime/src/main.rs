//! AuraOS Agentic Runtime Service
//!
//! Listens on the Aura bus for:
//!   - `action.execute` — execute actions
//!   - `agent.intent` — route intents to capabilities/skills
//!   - `agent.register_capability` — register service capabilities
//!
//! Publishes results and routing events.

use aura_action_runtime::{
    Action, ActionExecutor, Capability, CapabilityRegistry, IntentRouter, SkillStore,
};
use std::time::Duration;

fn main() {
    env_logger::init();
    println!("AuraOS Agentic Runtime starting...");

    let skill_store = SkillStore::load_default();
    let registry = CapabilityRegistry::new();
    let mut router = IntentRouter::new(registry, skill_store);

    let mut bus = aura_bus::client::OptionalBusClient::connect("aura-action-runtime");
    bus.subscribe("action.execute");
    bus.subscribe("agent.intent");
    bus.subscribe("agent.register_capability");

    println!("  Bus: {}", if bus.is_connected() { "connected" } else { "standalone" });
    println!("  Skills loaded: {}", router.skill_store().all().len());
    println!("  Ready. Waiting for events...\n");

    loop {
        for msg in bus.drain() {
            if let aura_bus::protocol::BusOp::Event = msg.op {
                match msg.topic.as_deref() {
                    Some("action.execute") => {
                        if let Some(payload) = msg.payload {
                            handle_action_payload(&mut bus, payload, router.skill_store());
                        }
                    }
                    Some("agent.intent") => {
                        if let Some(payload) = msg.payload {
                            let intent = payload
                                .as_str()
                                .or_else(|| payload.get("intent").and_then(|v| v.as_str()));
                            if let Some(intent_str) = intent {
                                router.route(intent_str, &mut bus);
                            } else {
                                bus.publish(
                                    "agent.intent_failed",
                                    serde_json::json!({
                                        "reason": "intent payload must be a string or contain an 'intent' field"
                                    }),
                                );
                            }
                        }
                    }
                    Some("agent.register_capability") => {
                        if let Some(payload) = msg.payload {
                            if let Ok(cap) = serde_json::from_value::<Capability>(payload) {
                                log::info!(
                                    "[main] Registering capability {}.{}",
                                    cap.service,
                                    cap.action
                                );
                                router.register_capability(cap);
                                bus.publish(
                                    "agent.capability_registered",
                                    serde_json::json!({ "ok": true }),
                                );
                            } else {
                                bus.publish(
                                    "agent.capability_registered",
                                    serde_json::json!({
                                        "ok": false,
                                        "error": "invalid capability payload"
                                    }),
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn handle_action_payload(
    bus: &mut aura_bus::client::OptionalBusClient,
    payload: serde_json::Value,
    skill_store: &SkillStore,
) {
    let action: Action = match serde_json::from_value(payload.clone()) {
        Ok(a) => a,
        Err(e) => {
            bus.publish(
                "action.failed",
                serde_json::json!({
                    "error": format!("Invalid action payload: {e}"),
                    "original": payload,
                }),
            );
            return;
        }
    };

    log::info!("[action-runtime] Executing: {:?}", action);
    let result = ActionExecutor::execute_with_context(&action, Some(skill_store), Some(bus));

    let topic = if result.success {
        "action.completed"
    } else {
        "action.failed"
    };

    bus.publish(topic, serde_json::to_value(&result).unwrap_or_default());
}
