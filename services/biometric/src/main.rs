//! AuraOS Biometric daemon
//!
//! Multi-modal biometric authentication placeholder.
//! Receives sensor data, performs template matching, publishes auth results.
//!
//! Bus subscriptions:
//!   biometric.enroll       → enroll a new biometric template
//!   biometric.authenticate → attempt authentication with sensor data
//!   biometric.delete       → remove a user's biometric data
//!
//! Bus publications:
//!   biometric.auth_request  → forward to user-manager for validation
//!   biometric.enrolled      → enrollment completed
//!   biometric.auth_result   → local matching result
//!   biometric.deleted       → biometric data removed

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Biometric daemon starting...");

    let store_path = std::env::var("AURA_BIOMETRIC_STORE")
        .unwrap_or_else(|_| "/var/lib/auraos/biometric".to_string());

    let store = BiometricStore::new(&store_path)
        .or_else(|e| {
            log::warn!("Failed to create biometric store at {}: {}. Using /tmp.", store_path, e);
            BiometricStore::new("/tmp/auraos-biometric")
        })
        .unwrap_or_else(|e| {
            log::error!("All biometric store fallbacks failed: {e}. Running without persistence.");
            BiometricStore::new_unchecked("/dev/null")
        });

    let mut state = BiometricState {
        store,
        enrolled_users: HashMap::new(),
    };

    // Load existing enrollments
    if let Ok(entries) = fs::read_dir(&state.store.root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".json") {
                if let Some(uid) = name.strip_suffix(".json") {
                    if let Ok(id) = uid.parse::<u64>() {
                        state.enrolled_users.insert(id, BiometricTemplate {
                            _user_id: id,
                            _methods: vec!["face".to_string(), "voice".to_string()],
                            _enrolled_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
                        });
                    }
                }
            }
        }
    }

    let mut bus = OptionalBusClient::connect("aura-biometric");
    bus.subscribe("biometric.enroll");
    bus.subscribe("biometric.authenticate");
    bus.subscribe("biometric.delete");

    if bus.is_connected() {
        println!("  Bus: connected ({} enrollment(s) loaded)", state.enrolled_users.len());
    } else {
        println!("  Bus: not available — running standalone");
    }

    println!("Biometric daemon ready.");

    loop {
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req { continue; }

            match msg.topic.as_deref() {
                Some("biometric.enroll") => handle_enroll(&mut state, &msg.payload, &mut bus),
                Some("biometric.authenticate") => handle_authenticate(&mut state, &msg.payload, &mut bus),
                Some("biometric.delete") => handle_delete(&mut state, &msg.payload, &mut bus),
                _ => {}
            }
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[biometric] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

struct BiometricState {
    store: BiometricStore,
    enrolled_users: HashMap<u64, BiometricTemplate>,
}

#[derive(Debug, Clone)]
struct BiometricTemplate {
    _user_id: u64,
    _methods: Vec<String>,
    _enrolled_at: u64,
}

struct BiometricStore {
    root: PathBuf,
}

impl BiometricStore {
    fn new(root: &str) -> std::io::Result<Self> {
        fs::create_dir_all(root)?;
        Ok(Self { root: PathBuf::from(root) })
    }

    fn new_unchecked(root: &str) -> Self {
        Self { root: PathBuf::from(root) }
    }

    fn save(&self, user_id: u64, template: &serde_json::Value) -> std::io::Result<()> {
        let path = self.root.join(format!("{}.json", user_id));
        fs::write(&path, template.to_string())?;
        Ok(())
    }

    fn delete(&self, user_id: u64) -> std::io::Result<()> {
        let path = self.root.join(format!("{}.json", user_id));
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

fn handle_enroll(state: &mut BiometricState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_u64()).unwrap_or(0);
    let method = p.get("method").and_then(|v| v.as_str()).unwrap_or("face");

    if user_id == 0 {
        log::warn!("[biometric] Enroll failed — no user_id");
        return;
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let template = serde_json::json!({
        "user_id": user_id,
        "method": method,
        "enrolled_at": now,
        "template_hash": format!("mock-template-{}", user_id),
    });

    if let Err(e) = state.store.save(user_id, &template) {
        log::warn!("[biometric] Failed to save template: {}", e);
        return;
    }

    state.enrolled_users.insert(user_id, BiometricTemplate {
        _user_id: user_id,
        _methods: vec![method.to_string()],
        _enrolled_at: now,
    });

    log::info!("[biometric] Enrolled user {} via {}", user_id, method);
    bus.publish("biometric.enrolled", serde_json::json!({
        "user_id": user_id,
        "method": method,
        "success": true,
    }));
}

fn handle_authenticate(state: &mut BiometricState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_u64());
    let method = p.get("method").and_then(|v| v.as_str()).unwrap_or("face");
    let confidence = p.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.0);

    // If a specific user_id is provided, check if they're enrolled
    if let Some(uid) = user_id {
        if state.enrolled_users.contains_key(&uid) {
            // Mock matching — in reality this would compare templates
            let match_confidence = if confidence > 0.0 { confidence } else { 0.95 };

            if match_confidence >= 0.7 {
                log::info!("[biometric] Match for user {} via {} ({:.0}%)", uid, method, match_confidence * 100.0);

                // Forward to user-manager for profile validation
                bus.publish("biometric.auth_request", serde_json::json!({
                    "user_id": uid.to_string(),
                    "method": method,
                    "confidence": match_confidence,
                }));

                bus.publish("biometric.auth_result", serde_json::json!({
                    "user_id": uid,
                    "method": method,
                    "matched": true,
                    "confidence": match_confidence,
                }));
            } else {
                log::info!("[biometric] Low confidence for user {}: {:.0}%", uid, match_confidence * 100.0);
                bus.publish("biometric.auth_result", serde_json::json!({
                    "user_id": uid,
                    "method": method,
                    "matched": false,
                    "confidence": match_confidence,
                }));
            }
        } else {
            log::warn!("[biometric] User {} not enrolled", uid);
            bus.publish("biometric.auth_result", serde_json::json!({
                "user_id": uid,
                "method": method,
                "matched": false,
                "reason": "not_enrolled",
            }));
        }
        return;
    }

    // No user_id provided — attempt identification across all enrolled users
    // (In reality, this would compare against all templates)
    if let Some((uid, _template)) = state.enrolled_users.iter().next() {
        let uid = *uid;
        let match_confidence = if confidence > 0.0 { confidence } else { 0.92 };

        log::info!("[biometric] Identified user {} via {} ({:.0}%)", uid, method, match_confidence * 100.0);
        bus.publish("biometric.auth_request", serde_json::json!({
            "user_id": uid.to_string(),
            "method": method,
            "confidence": match_confidence,
        }));
    } else {
        log::warn!("[biometric] No enrolled users");
        bus.publish("biometric.auth_result", serde_json::json!({
            "matched": false,
            "reason": "no_enrollments",
        }));
    }
}

fn handle_delete(state: &mut BiometricState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_u64()).unwrap_or(0);

    if user_id == 0 {
        return;
    }

    if let Err(e) = state.store.delete(user_id) {
        log::warn!("[biometric] Failed to delete template: {}", e);
        return;
    }

    state.enrolled_users.remove(&user_id);
    log::info!("[biometric] Deleted templates for user {}", user_id);
    bus.publish("biometric.deleted", serde_json::json!({
        "user_id": user_id,
    }));
}
