//! AuraOS Intent Parser daemon
//!
//! Keyword-based natural language intent detection.
//! Receives text via bus, publishes structured intents.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_MIN_CONFIDENCE: f32 = 0.6;
const SUPPRESS_SECONDS: u64 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ParsedIntent {
    action: String,
    category: String,
    confidence: f32,
    entities: Vec<Entity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entity {
    kind: String,
    value: String,
}

#[derive(Debug, Clone)]
struct RegisteredPattern {
    pattern: String,
    intent_action: String,
    intent_category: String,
}

struct IntentState {
    min_confidence: f32,
    suppressed_until: u64,
    custom_patterns: Vec<RegisteredPattern>,
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Intent Parser starting...");

    let min_confidence = std::env::var("AURA_INTENTS_MIN_CONFIDENCE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MIN_CONFIDENCE);

    let mut state = IntentState {
        min_confidence,
        suppressed_until: 0,
        custom_patterns: Vec::new(),
    };

    let mut bus = OptionalBusClient::connect("aura-intents");
    bus.subscribe("intent.parse");
    bus.subscribe("intent.register");
    bus.subscribe("companion.speaking");

    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    println!("  Min confidence: {:.0}%", min_confidence * 100.0);
    println!("Intent parser ready.");

    loop {
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            let topic = msg.topic.as_deref().unwrap_or("");
            let payload = msg.payload.clone().unwrap_or(serde_json::Value::Null);

            match topic {
                "intent.parse" => {
                    let now = now_secs();
                    if now < state.suppressed_until {
                        log::debug!("[intents] Suppressed — companion speaking");
                        continue;
                    }

                    let text = payload.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    if text.is_empty() {
                        log::warn!("[intents] Empty parse request");
                        continue;
                    }

                    log::info!("[intents] Parsing: {}", text);
                    bus.publish(
                        "companion.listening",
                        serde_json::json!({ "reason": "intent_parsing" }),
                    );

                    if let Some(intent) = parse_intent(text, &state.custom_patterns) {
                        log::info!(
                            "[intents] Detected '{}' (confidence: {:.0}%)",
                            intent.action,
                            intent.confidence * 100.0
                        );

                        bus.publish(
                            "intent.confidence",
                            serde_json::json!({
                                "action": &intent.action,
                                "confidence": intent.confidence,
                            }),
                        );

                        if intent.confidence >= state.min_confidence {
                            bus.publish(
                                "intent.detected",
                                serde_json::json!({
                                    "action": &intent.action,
                                    "category": &intent.category,
                                    "confidence": intent.confidence,
                                    "entities": intent.entities,
                                    "raw_text": text,
                                }),
                            );

                            let executed = simulate_execute(&intent);
                            if executed {
                                bus.publish(
                                    "intent.executed",
                                    serde_json::json!({
                                        "action": &intent.action,
                                        "success": true,
                                    }),
                                );
                            } else {
                                bus.publish(
                                    "intent.failed",
                                    serde_json::json!({
                                        "action": &intent.action,
                                        "error": "No executor available",
                                    }),
                                );
                            }
                        } else {
                            log::info!(
                                "[intents] Confidence below threshold ({:.2} < {:.2})",
                                intent.confidence,
                                state.min_confidence
                            );
                            bus.publish(
                                "intent.failed",
                                serde_json::json!({
                                    "action": &intent.action,
                                    "error": "Confidence below threshold",
                                    "confidence": intent.confidence,
                                }),
                            );
                        }
                    } else {
                        log::info!("[intents] No intent recognized");
                        bus.publish(
                            "intent.failed",
                            serde_json::json!({
                                "error": "No intent recognized",
                                "raw_text": text,
                            }),
                        );
                    }
                }
                "intent.register" => {
                    if let (Some(pattern), Some(action)) = (
                        payload.get("pattern").and_then(|v| v.as_str()),
                        payload.get("intent").and_then(|v| v.as_str()),
                    ) {
                        let category = payload
                            .get("category")
                            .and_then(|v| v.as_str())
                            .unwrap_or("custom")
                            .to_string();
                        state.custom_patterns.push(RegisteredPattern {
                            pattern: pattern.to_string(),
                            intent_action: action.to_string(),
                            intent_category: category.clone(),
                        });
                        log::info!(
                            "[intents] Registered pattern '{}' -> {} ({})",
                            pattern,
                            action,
                            category
                        );
                    }
                }
                "companion.speaking" => {
                    let now = now_secs();
                    state.suppressed_until = now + SUPPRESS_SECONDS;
                    log::debug!(
                        "[intents] Suppressed for {}s (companion speaking)",
                        SUPPRESS_SECONDS
                    );
                }
                _ => {}
            }
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[intents] SIGTERM received — shutting down gracefully");
            break;
        }

        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn parse_intent(text: &str, custom: &[RegisteredPattern]) -> Option<ParsedIntent> {
    let lower = text.to_lowercase();

    // Check custom patterns first
    for pat in custom {
        if lower.contains(&pat.pattern.to_lowercase()) {
            return Some(ParsedIntent {
                action: pat.intent_action.clone(),
                category: pat.intent_category.clone(),
                confidence: 0.9,
                entities: vec![],
            });
        }
    }

    // Built-in keyword matching
    if let Some(app) = extract_after(&lower, "open ") {
        return Some(ParsedIntent {
            action: "app.launch".into(),
            category: "system".into(),
            confidence: 0.95,
            entities: vec![Entity {
                kind: "app".into(),
                value: app.to_string(),
            }],
        });
    }

    if let Some(app) = extract_after(&lower, "close ") {
        return Some(ParsedIntent {
            action: "app.close".into(),
            category: "system".into(),
            confidence: 0.95,
            entities: vec![Entity {
                kind: "app".into(),
                value: app.to_string(),
            }],
        });
    }

    if lower.contains("volume up")
        || lower.contains("turn up the volume")
        || lower.contains("louder")
    {
        return Some(ParsedIntent {
            action: "audio.volume_up".into(),
            category: "system".into(),
            confidence: 0.9,
            entities: vec![],
        });
    }

    if lower.contains("volume down")
        || lower.contains("turn down the volume")
        || lower.contains("quieter")
    {
        return Some(ParsedIntent {
            action: "audio.volume_down".into(),
            category: "system".into(),
            confidence: 0.9,
            entities: vec![],
        });
    }

    if lower.contains("mute") || lower.contains("silence") {
        return Some(ParsedIntent {
            action: "audio.mute".into(),
            category: "system".into(),
            confidence: 0.85,
            entities: vec![],
        });
    }

    if lower.contains("brightness up") || lower.contains("brighter") {
        return Some(ParsedIntent {
            action: "display.brightness_up".into(),
            category: "system".into(),
            confidence: 0.9,
            entities: vec![],
        });
    }

    if lower.contains("brightness down") || lower.contains("dimmer") || lower.contains("darker")
    {
        return Some(ParsedIntent {
            action: "display.brightness_down".into(),
            category: "system".into(),
            confidence: 0.9,
            entities: vec![],
        });
    }

    if lower.contains("what time is it")
        || lower.contains("current time")
        || lower.contains("what's the time")
    {
        return Some(ParsedIntent {
            action: "query.time".into(),
            category: "information".into(),
            confidence: 0.95,
            entities: vec![],
        });
    }

    if lower.contains("who are you")
        || lower.contains("what is your name")
        || lower.contains("what are you")
    {
        return Some(ParsedIntent {
            action: "query.identity".into(),
            category: "information".into(),
            confidence: 0.95,
            entities: vec![],
        });
    }

    if lower.contains("shutdown") || lower.contains("power off") || lower.contains("turn off") {
        return Some(ParsedIntent {
            action: "system.shutdown".into(),
            category: "system".into(),
            confidence: 0.85,
            entities: vec![],
        });
    }

    if lower.contains("reboot") || lower.contains("restart") {
        return Some(ParsedIntent {
            action: "system.reboot".into(),
            category: "system".into(),
            confidence: 0.85,
            entities: vec![],
        });
    }

    if lower.contains("sleep") || lower.contains("suspend") {
        return Some(ParsedIntent {
            action: "system.sleep".into(),
            category: "system".into(),
            confidence: 0.85,
            entities: vec![],
        });
    }

    if lower.contains("take a screenshot")
        || lower.contains("screenshot")
        || lower.contains("capture screen")
    {
        return Some(ParsedIntent {
            action: "system.screenshot".into(),
            category: "system".into(),
            confidence: 0.9,
            entities: vec![],
        });
    }

    if let Some(query) = extract_after(&lower, "search for ") {
        return Some(ParsedIntent {
            action: "web.search".into(),
            category: "information".into(),
            confidence: 0.9,
            entities: vec![Entity {
                kind: "query".into(),
                value: query.to_string(),
            }],
        });
    }

    if let Some(query) = lower.strip_prefix("search ") {
        let query = query.trim();
        if !query.is_empty() {
            return Some(ParsedIntent {
                action: "web.search".into(),
                category: "information".into(),
                confidence: 0.85,
                entities: vec![Entity {
                    kind: "query".into(),
                    value: query.to_string(),
                }],
            });
        }
    }

    None
}

fn extract_after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.find(prefix).map(|i| text[i + prefix.len()..].trim())
}

fn simulate_execute(intent: &ParsedIntent) -> bool {
    matches!(intent.action.as_str(),
        "app.launch" | "app.close"
        | "audio.volume_up" | "audio.volume_down" | "audio.mute"
        | "display.brightness_up" | "display.brightness_down"
        | "query.time" | "query.identity"
        | "system.shutdown" | "system.reboot" | "system.sleep" | "system.screenshot"
        | "web.search"
    )
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
