//! AuraOS Memory daemon
//!
//! Persistent memory store for the companion.
//! Stores/retrieves memories as JSON files on disk.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_MEMORY_PATH: &str = "/var/lib/auraos/memory";
const PRUNE_INTERVAL_SECS: u64 = 3600; // 1 hour
const PRUNE_AGE_DAYS: u64 = 90;
const PRUNE_IMPORTANCE_THRESHOLD: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Memory {
    id: String,
    timestamp: u64,
    category: String,
    content: String,
    tags: Vec<String>,
    importance: u8,
}

struct MemoryState {
    path: PathBuf,
    memories: HashMap<String, Memory>,
    last_prune: u64,
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Memory Service starting...");

    let path = std::env::var("AURA_MEMORY_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_MEMORY_PATH));

    if let Err(e) = fs::create_dir_all(&path) {
        log::error!("Failed to create memory directory {}: {}", path.display(), e);
    }

    let mut state = MemoryState {
        path: path.clone(),
        memories: HashMap::new(),
        last_prune: 0,
    };

    load_memories(&mut state);

    let mut bus = OptionalBusClient::connect("aura-memory");
    bus.subscribe("memory.store");
    bus.subscribe("memory.retrieve");
    bus.subscribe("memory.delete");
    bus.subscribe("memory.search");

    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    println!("  Memory path: {}", path.display());
    println!("  Memories loaded: {}", state.memories.len());
    println!("Memory service ready.");

    loop {
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            let topic = msg.topic.as_deref().unwrap_or("");
            let payload = msg.payload.clone().unwrap_or(serde_json::Value::Null);

            match topic {
                "memory.store" => {
                    let memory = Memory {
                        id: payload
                            .get("id")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| uuid()),
                        timestamp: now_secs(),
                        category: payload
                            .get("category")
                            .and_then(|v| v.as_str())
                            .unwrap_or("fact")
                            .to_string(),
                        content: payload
                            .get("content")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        tags: payload
                            .get("tags")
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default(),
                        importance: payload
                            .get("importance")
                            .and_then(|v| v.as_u64())
                            .map(|n| (n as u8).clamp(1, 10))
                            .unwrap_or(5),
                    };

                    if memory.content.is_empty() {
                        log::warn!("[memory] Empty store request");
                        continue;
                    }

                    if let Err(e) = save_memory_file(&state.path, &memory) {
                        log::error!("[memory] Failed to save memory {}: {}", memory.id, e);
                        continue;
                    }

                    state.memories.insert(memory.id.clone(), memory.clone());
                    log::info!(
                        "[memory] Stored {} (category: {}, importance: {})",
                        memory.id,
                        memory.category,
                        memory.importance
                    );

                    bus.publish(
                        "memory.stored",
                        serde_json::json!({
                            "id": memory.id,
                            "success": true,
                        }),
                    );

                    maybe_prune(&mut state);
                }
                "memory.retrieve" => {
                    let id = payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    if let Some(mem) = state.memories.get(id) {
                        bus.publish(
                            "memory.result",
                            serde_json::json!({
                                "found": true,
                                "memory": mem,
                            }),
                        );
                    } else {
                        bus.publish(
                            "memory.result",
                            serde_json::json!({
                                "found": false,
                                "id": id,
                            }),
                        );
                    }
                }
                "memory.delete" => {
                    let id = payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    if id.is_empty() {
                        continue;
                    }
                    let file_path = state.path.join(format!("{}.json", id));
                    if file_path.exists() {
                        if let Err(e) = fs::remove_file(&file_path) {
                            log::error!("[memory] Failed to delete {}: {}", id, e);
                        }
                    }
                    state.memories.remove(id);
                    log::info!("[memory] Deleted {}", id);
                    bus.publish(
                        "memory.deleted",
                        serde_json::json!({
                            "id": id,
                            "success": true,
                        }),
                    );
                }
                "memory.search" => {
                    let query = payload
                        .get("query")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase();
                    let mut results: Vec<&Memory> = state
                        .memories
                        .values()
                        .filter(|m| {
                            m.content.to_lowercase().contains(&query)
                                || m.tags.iter().any(|t| t.to_lowercase().contains(&query))
                        })
                        .collect();

                    results.sort_by(|a, b| b.importance.cmp(&a.importance));

                    let results: Vec<Memory> = results.into_iter().cloned().collect();

                    bus.publish(
                        "memory.result",
                        serde_json::json!({
                            "found": !results.is_empty(),
                            "count": results.len(),
                            "memories": results,
                        }),
                    );
                }
                _ => {}
            }
        }

        maybe_prune(&mut state);

        if aura_bus::signals::shutdown_requested() {
            log::info!("[memory] SIGTERM received — shutting down gracefully");
            break;
        }

        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn load_memories(state: &mut MemoryState) {
    let Ok(entries) = fs::read_dir(&state.path) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(mem) = serde_json::from_str::<Memory>(&content) {
            state.memories.insert(mem.id.clone(), mem);
        }
    }
}

fn save_memory_file(dir: &Path, mem: &Memory) -> std::io::Result<()> {
    let path = dir.join(format!("{}.json", mem.id));
    let json = serde_json::to_string_pretty(mem)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(path, json)
}

fn maybe_prune(state: &mut MemoryState) {
    let now = now_secs();
    if now.saturating_sub(state.last_prune) < PRUNE_INTERVAL_SECS {
        return;
    }
    state.last_prune = now;

    let cutoff = now.saturating_sub(PRUNE_AGE_DAYS * 24 * 3600);
    let to_prune: Vec<String> = state
        .memories
        .values()
        .filter(|m| m.importance < PRUNE_IMPORTANCE_THRESHOLD && m.timestamp < cutoff)
        .map(|m| m.id.clone())
        .collect();

    for id in &to_prune {
        let path = state.path.join(format!("{}.json", id));
        if let Err(e) = fs::remove_file(&path) {
            log::warn!("[memory] Failed to prune file {}: {}", id, e);
        }
        state.memories.remove(id);
    }

    if !to_prune.is_empty() {
        log::info!(
            "[memory] Pruned {} old low-importance memories",
            to_prune.len()
        );
    }
}

fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
