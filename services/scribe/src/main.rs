//! AuraOS Scribe daemon
//!
//! Bus-connected service that logs activity events and answers
//! context-recovery queries.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_scribe::{ActivityLogger, PrivacyConfig, Summarizer};
use serde_json::Value;
use std::time::{Duration, Instant};

const SUBSCRIBED_TOPICS: &[&str] = &[
    "context.changed",
    "shell.command_executed",
    "file.opened",
    "window.focused",
    "filesystem.changed",
    "agent.intent_matched",
];

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("AuraOS Scribe starting...");

    let privacy = PrivacyConfig::from_env();
    if !privacy.enabled {
        log::info!("Scribe logging is disabled via AURA_SCRIBE_ENABLED");
    }

    let mut logger = match ActivityLogger::new() {
        Ok(l) => l,
        Err(e) => {
            log::error!("Failed to initialise activity logger: {}", e);
            std::process::exit(1);
        }
    };

    let mut bus = OptionalBusClient::connect("aura-scribe");
    for topic in SUBSCRIBED_TOPICS {
        bus.subscribe(topic);
    }

    log::info!(
        "Bus: {}",
        if bus.is_connected() {
            "connected"
        } else {
            "standalone"
        }
    );
    log::info!("Ready.");

    let mut last_maintenance = Instant::now();
    let maintenance_interval = Duration::from_secs(3600);

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("SIGTERM received — shutting down");
            break;
        }

        // Process all pending bus messages
        for msg in bus.drain() {
            match msg.op {
                BusOp::Event => handle_event(&mut bus, &mut logger, msg),
                BusOp::Req => handle_request(&mut bus, &mut logger, msg),
                _ => {}
            }
        }

        // Periodic maintenance: purge stale entries
        if last_maintenance.elapsed() >= maintenance_interval {
            if let Err(e) = logger.purge_old_entries() {
                log::warn!("Periodic purge failed: {}", e);
            }
            last_maintenance = Instant::now();
        }

        // Publish newly-detected projects
        for project in logger.take_new_projects() {
            bus.publish(
                "scribe.project_detected",
                serde_json::json!({
                    "project": project,
                    "timestamp": aura_bus::protocol::now_secs(),
                }),
            );
        }

        std::thread::sleep(Duration::from_millis(50));
    }

    log::info!("AuraOS Scribe stopped.");
}

fn topic_to_event_type(topic: &str) -> &str {
    match topic {
        "context.changed" => "app_switch",
        "shell.command_executed" => "command",
        "file.opened" => "file_open",
        "window.focused" => "window_focus",
        "filesystem.changed" => "file_change",
        "agent.intent_matched" => "agent_action",
        _ => "event",
    }
}

fn handle_event(
    bus: &mut OptionalBusClient,
    logger: &mut ActivityLogger,
    msg: aura_bus::protocol::BusMsg,
) {
    let topic = msg.topic.as_deref().unwrap_or("");
    let payload = msg.payload.unwrap_or(Value::Null);
    let source = msg.from.as_deref().unwrap_or(topic);
    let event_type = topic_to_event_type(topic);

    match logger.log_event(source, event_type, payload) {
        Ok(Some(new_session)) => {
            bus.publish(
                "scribe.session_changed",
                serde_json::json!({
                    "session_id": new_session,
                    "timestamp": aura_bus::protocol::now_secs(),
                }),
            );
        }
        Ok(None) => {}
        Err(e) => {
            log::warn!("Failed to log event from {}: {}", source, e);
        }
    }
}

fn handle_request(
    bus: &mut OptionalBusClient,
    logger: &mut ActivityLogger,
    msg: aura_bus::protocol::BusMsg,
) {
    let topic = msg.topic.as_deref().unwrap_or("");
    let id = msg.id.as_deref().unwrap_or("");
    let payload = msg.payload.unwrap_or(Value::Null);

    let entries = match logger.read_entries() {
        Ok(e) => e,
        Err(e) => {
            bus.reply_err(id, format!("read failed: {}", e));
            return;
        }
    };

    match topic {
        "scribe.query" => {
            let query = payload.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let result = Summarizer::natural_query(&entries, query);
            bus.reply_ok(id, result);
        }
        "scribe.search" => {
            let terms: Vec<String> = payload
                .get("terms")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let days = payload.get("days").and_then(|v| v.as_u64()).unwrap_or(7) as u32;
            let results = Summarizer::search(&entries, &terms, days);
            bus.reply_ok(id, serde_json::to_value(results).unwrap_or_default());
        }
        "scribe.summary" => {
            let period = payload.get("period").and_then(|v| v.as_str()).unwrap_or("today");
            let result = match period {
                "week" => Summarizer::natural_query(&entries, "summarize my week"),
                "yesterday" => Summarizer::natural_query(&entries, "what was I working on yesterday"),
                _ => Summarizer::natural_query(&entries, "today"),
            };
            bus.reply_ok(id, result);
        }
        "scribe.projects" => {
            let projects = Summarizer::list_projects(&entries);
            bus.reply_ok(id, serde_json::to_value(projects).unwrap_or_default());
        }
        _ => {
            bus.reply_err(id, format!("unknown request topic: {}", topic));
        }
    }
}
