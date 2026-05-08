//! AuraOS Memory v2 Service
//!
//! Episodic Memory + Knowledge Graph daemon.
//! Connects to the Aura bus, ingests activity events, and answers queries.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_memory_v2::{EntityType, MemoryService};
use std::time::{Duration, Instant};

const LOOP_INTERVAL: Duration = Duration::from_millis(500);
const SAVE_INTERVAL: Duration = Duration::from_secs(300); // 5 minutes
const TICK_INTERVAL: Duration = Duration::from_secs(30);  // episode generation
const INSIGHT_INTERVAL: Duration = Duration::from_secs(3600); // 1 hour

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Memory v2 starting...");

    let mut service = MemoryService::new();

    let mut bus = OptionalBusClient::connect("aura-memory-v2");
    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    let topics = [
        "context.changed",
        "file.opened",
        "shell.command_executed",
        "semantic.file_tagged",
        "scribe.session_changed",
        "scribe.project_detected",
        "mesh.device_appeared",
        "memory.query",
        "memory.entities",
        "memory.relationships",
        "memory.projects",
        "memory.timeline",
        "memory.ask",
    ];
    for topic in &topics {
        bus.subscribe(topic);
    }

    println!("  Memory v2 ready. Tracking user activity.");

    let mut last_save = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_insight = Instant::now();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[memory-v2] SIGTERM received — saving and shutting down");
            service.save();
            break;
        }

        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    if let Some(topic) = msg.topic.as_deref() {
                        handle_message(&mut service, &mut bus, topic, &msg);
                    }
                }
                _ => {}
            }
        }

        // Publish any new entity discoveries
        for (entity_type, name, id) in service.drain_discoveries() {
            bus.publish(
                "memory.entity_discovered",
                serde_json::json!({
                    "entity_type": entity_type,
                    "name": name,
                    "id": id,
                    "timestamp": aura_bus::protocol::now_secs(),
                }),
            );
        }

        // Publish any new project detections
        for project in service.drain_project_detections() {
            bus.publish(
                "memory.project_detected",
                serde_json::json!({
                    "project": project,
                    "timestamp": aura_bus::protocol::now_secs(),
                }),
            );
        }

        // Periodic episode generation from transient state
        if last_tick.elapsed() >= TICK_INTERVAL {
            service.tick();
            last_tick = Instant::now();
        }

        // Periodic auto-save
        if last_save.elapsed() >= SAVE_INTERVAL {
            service.save();
            last_save = Instant::now();
            log::debug!("[memory-v2] Auto-saved state");
        }

        // Periodic insights
        if last_insight.elapsed() >= INSIGHT_INTERVAL {
            for insight in service.generate_insights() {
                bus.publish(
                    "memory.insight",
                    serde_json::json!({
                        "message": insight,
                        "timestamp": aura_bus::protocol::now_secs(),
                    }),
                );
            }
            last_insight = Instant::now();
        }

        std::thread::sleep(LOOP_INTERVAL);
    }
}

fn handle_message(
    service: &mut MemoryService,
    bus: &mut OptionalBusClient,
    topic: &str,
    msg: &aura_bus::protocol::BusMsg,
) {
    match topic {
        // ── Ingestion events ────────────────────────────────────────────────
        "context.changed" => {
            if let Some(ref p) = msg.payload {
                service.process_context_changed(p);
            }
        }
        "file.opened" => {
            if let Some(ref p) = msg.payload {
                service.process_file_opened(p);
            }
        }
        "shell.command_executed" => {
            if let Some(ref p) = msg.payload {
                service.process_command_executed(p);
            }
        }
        "semantic.file_tagged" => {
            if let Some(ref p) = msg.payload {
                service.process_file_tagged(p);
            }
        }
        "scribe.session_changed" => {
            if let Some(ref p) = msg.payload {
                service.process_session_changed(p);
            }
        }
        "scribe.project_detected" => {
            if let Some(ref p) = msg.payload {
                service.process_project_detected(p);
            }
        }
        "mesh.device_appeared" => {
            if let Some(ref p) = msg.payload {
                service.process_device_appeared(p);
            }
        }

        // ── Request handlers ────────────────────────────────────────────────
        "memory.query" => {
            if let Some(ref id) = msg.id {
                let query = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("query"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let episodes = service.query_episodes(query);
                let payload = serde_json::json!({
                    "query": query,
                    "episodes": episodes,
                });
                bus.reply_ok(id, payload);
            }
        }
        "memory.entities" => {
            if let Some(ref id) = msg.id {
                let name = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("name"))
                    .and_then(|v| v.as_str());
                let ty = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("type"))
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<EntityType>().ok());
                let entities = service.query_entities(name, ty);
                let payload = serde_json::json!({
                    "entities": entities,
                });
                bus.reply_ok(id, payload);
            }
        }
        "memory.relationships" => {
            if let Some(ref id) = msg.id {
                let entity_id = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("entity_id"))
                    .and_then(|v| v.as_str());
                let rel_type = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("rel_type"))
                    .and_then(|v| v.as_str());
                let relationships = service.query_relationships(entity_id, rel_type);
                let payload = serde_json::json!({
                    "relationships": relationships,
                });
                bus.reply_ok(id, payload);
            }
        }
        "memory.projects" => {
            if let Some(ref id) = msg.id {
                let projects = service.query_projects();
                let payload = serde_json::json!({
                    "projects": projects,
                });
                bus.reply_ok(id, payload);
            }
        }
        "memory.timeline" => {
            if let Some(ref id) = msg.id {
                let start = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("start"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let end = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("end"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(u64::MAX);
                let ep_type = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("type"))
                    .and_then(|v| v.as_str());
                let episodes = service.query_timeline(start, end, ep_type);
                let payload = serde_json::json!({
                    "start": start,
                    "end": end,
                    "episodes": episodes,
                });
                bus.reply_ok(id, payload);
            }
        }
        "memory.ask" => {
            if let Some(ref id) = msg.id {
                let query = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("query"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let answer = service.ask(query);
                bus.reply_ok(id, answer);
            }
        }
        _ => {}
    }
}
