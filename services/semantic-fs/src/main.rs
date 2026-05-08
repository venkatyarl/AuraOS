//! AuraOS Semantic File System Service
//!
//! Bus integration for the semantic file system:
//!   - Connects as "aura-semantic-fs"
//!   - Subscribes to filesystem.changed, session.switched
//!   - Handles semantic.search, semantic.tags, semantic.index_status, semantic.related
//!   - Publishes semantic.index_updated, semantic.file_tagged

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_semantic_fs::SemanticFs;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Semantic FS starting...");

    let semantic = Arc::new(SemanticFs::new());

    // Initial scan in background so bus connection isn't blocked
    let semantic_scan = Arc::clone(&semantic);
    thread::spawn(move || {
        let newly_tagged = semantic_scan.scan();
        log::info!(
            "[semantic-fs] Initial scan complete: {} files",
            semantic_scan.index.read().unwrap().file_count()
        );
        // Events will be published once the main loop has bus access
        // We store the count for now; events are best-effort
        let _ = newly_tagged;
    });

    let mut bus = OptionalBusClient::connect("aura-semantic-fs");
    bus.subscribe("filesystem.changed");
    bus.subscribe("session.switched");
    bus.subscribe("semantic.search");
    bus.subscribe("semantic.tags");
    bus.subscribe("semantic.index_status");
    bus.subscribe("semantic.related");

    // Give the background scan a moment
    thread::sleep(Duration::from_secs(1));

    bus.publish("semantic.index_updated", semantic.index_status());

    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available — running standalone");
    }

    println!("Semantic FS ready.");

    let mut last_scan = Instant::now();

    loop {
        // Auto-rescan every 5 minutes
        if last_scan.elapsed() >= Duration::from_secs(300) {
            let newly_tagged = semantic.scan();
            bus.publish("semantic.index_updated", semantic.index_status());
            for entry in newly_tagged {
                bus.publish(
                    "semantic.file_tagged",
                    serde_json::json!({
                        "path": entry.path,
                        "tags": entry.tags,
                    }),
                );
            }
            last_scan = Instant::now();
        }

        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    let topic = msg.topic.as_deref().unwrap_or("unknown");
                    match topic {
                        "filesystem.changed" => {
                            log::debug!(
                                "[semantic-fs] filesystem.changed received, triggering rescan"
                            );
                            let newly_tagged = semantic.scan();
                            bus.publish("semantic.index_updated", semantic.index_status());
                            for entry in newly_tagged {
                                bus.publish(
                                    "semantic.file_tagged",
                                    serde_json::json!({
                                        "path": entry.path,
                                        "tags": entry.tags,
                                    }),
                                );
                            }
                            last_scan = Instant::now();
                        }
                        "session.switched" => {
                            let user = msg
                                .payload
                                .as_ref()
                                .and_then(|p| p["user"].as_str())
                                .unwrap_or("unknown");
                            log::info!(
                                "[semantic-fs] Session switched to '{}' — updating index paths",
                                user
                            );
                            // In a full implementation, update scan paths per user
                        }
                        "semantic.search" => {
                            if let Some(p) = &msg.payload {
                                let query = p.get("query").and_then(|v| v.as_str()).unwrap_or("");
                                let results = semantic.search(query);
                                let payload = serde_json::json!({ "results": results });
                                if let Some(id) = &msg.id {
                                    bus.reply_ok(id, payload);
                                } else {
                                    bus.publish("semantic.search.results", payload);
                                }
                            }
                        }
                        "semantic.tags" => {
                            if let Some(p) = &msg.payload {
                                let path = p.get("path").and_then(|v| v.as_str()).unwrap_or("");
                                let path_buf = PathBuf::from(path);
                                let tags = semantic.tags_for_path(&path_buf).unwrap_or_default();
                                let payload =
                                    serde_json::json!({ "path": path, "tags": tags });
                                if let Some(id) = &msg.id {
                                    bus.reply_ok(id, payload);
                                } else {
                                    bus.publish("semantic.tags.result", payload);
                                }
                            }
                        }
                        "semantic.index_status" => {
                            let payload = semantic.index_status();
                            if let Some(id) = &msg.id {
                                bus.reply_ok(id, payload);
                            } else {
                                bus.publish("semantic.index_status.result", payload);
                            }
                        }
                        "semantic.related" => {
                            if let Some(p) = &msg.payload {
                                let path = p.get("path").and_then(|v| v.as_str()).unwrap_or("");
                                let path_buf = PathBuf::from(path);
                                let related = semantic.related_files(&path_buf);
                                let related_str: Vec<String> = related
                                    .iter()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .collect();
                                let payload =
                                    serde_json::json!({ "path": path, "related": related_str });
                                if let Some(id) = &msg.id {
                                    bus.reply_ok(id, payload);
                                } else {
                                    bus.publish("semantic.related.result", payload);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[semantic-fs] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}
