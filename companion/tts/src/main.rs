//! AuraOS TTS Companion Daemon
//!
//! Connects to aura-bus, handles tts.* topics, and synthesizes
//! speech using espeak-ng (with mock fallback).

use aura_bus::client::OptionalBusClient;
use aura_companion_tts::{EspeakEngine, SpeechPriority, SpeechRequest, TtsEngine, Voice};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("aura-tts starting...");

    let default_voice = std::env::var("AURA_TTS_VOICE").unwrap_or_else(|_| "default".to_string());
    let default_speed = std::env::var("AURA_TTS_SPEED")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(1.0);

    let mut bus = OptionalBusClient::connect("aura-tts");
    bus.subscribe("tts.speak");
    bus.subscribe("tts.stop");
    bus.subscribe("tts.set_voice");

    let engine = EspeakEngine::new().ok();
    let mock_mode = engine.is_none();

    if mock_mode {
        log::warn!("espeak-ng not available — mock mode enabled");
    } else {
        log::info!("TTS engine ready (espeak-ng)");
    }

    let (result_tx, result_rx) = channel::<(String, serde_json::Value)>();
    let mut current_handle: Option<std::thread::JoinHandle<()>> = None;
    let mut queue: Vec<SpeechRequest> = Vec::new();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("aura-tts: SIGTERM received, shutting down");
            break;
        }

        for msg in bus.drain() {
            let topic = msg.topic.as_deref().unwrap_or("");
            let payload = msg.payload.unwrap_or(serde_json::Value::Null);

            match topic {
                "tts.speak" => {
                    let text = payload
                        .get("text")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let voice = payload
                        .get("voice")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&default_voice)
                        .to_string();
                    let speed = payload
                        .get("speed")
                        .and_then(|v| v.as_f64())
                        .map(|f| f as f32)
                        .unwrap_or(default_speed);
                    let priority_str = payload
                        .get("priority")
                        .and_then(|v| v.as_str())
                        .unwrap_or("queue");

                    let voice_enum = match voice.as_str() {
                        "male" => Voice::Male,
                        "female" => Voice::Female,
                        "child" => Voice::Child,
                        "" | "default" => Voice::Default,
                        _ => Voice::Custom(voice.clone()),
                    };

                    let priority = match priority_str {
                        "interrupt" => SpeechPriority::Interrupt,
                        "background" => SpeechPriority::Background,
                        _ => SpeechPriority::Queue,
                    };

                    let req = SpeechRequest::new(text, voice_enum, priority.clone()).with_speed(speed);

                    if priority == SpeechPriority::Interrupt {
                        queue.clear();
                        if let Some(handle) = current_handle.take() {
                            let _ = handle;
                        }
                        queue.push(req);
                    } else {
                        queue.push(req);
                    }

                    if current_handle.is_none() && !queue.is_empty() {
                        process_next(&mut current_handle, &mut queue, &result_tx, mock_mode);
                    }
                }
                "tts.stop" => {
                    queue.clear();
                    if let Some(handle) = current_handle.take() {
                        let _ = handle;
                    }
                    bus.publish("tts.finished", serde_json::json!({ "reason": "stopped" }));
                }
                "tts.set_voice" => {
                    if let Some(voice) = payload.get("voice").and_then(|v| v.as_str()) {
                        log::info!("Default voice set to: {}", voice);
                    }
                }
                _ => {}
            }
        }

        if let Some(ref handle) = current_handle {
            if handle.is_finished() {
                current_handle = None;
                if queue.is_empty() {
                    bus.publish("tts.finished", serde_json::json!({ "reason": "completed" }));
                } else {
                    process_next(&mut current_handle, &mut queue, &result_tx, mock_mode);
                }
            }
        }

        while let Ok((topic, payload)) = result_rx.try_recv() {
            bus.publish(&topic, payload);
        }

        thread::sleep(Duration::from_millis(50));
    }

    log::info!("aura-tts exited");
}

fn process_next(
    current: &mut Option<std::thread::JoinHandle<()>>,
    queue: &mut Vec<SpeechRequest>,
    result_tx: &std::sync::mpsc::Sender<(String, serde_json::Value)>,
    mock_mode: bool,
) {
    if queue.is_empty() {
        return;
    }
    let req = queue.remove(0);
    let tx = result_tx.clone();

    *current = Some(thread::spawn(move || {
        let _ = tx.send((
            "tts.speaking".to_string(),
            serde_json::json!({
                "id": req.id,
                "text": &req.text,
            }),
        ));

        if mock_mode {
            log::info!("[mock TTS] Would speak: {}", req.text);
            thread::sleep(Duration::from_millis(500));
        } else {
            match EspeakEngine::new() {
                Ok(engine) => {
                    if let Err(e) = engine.speak(&req) {
                        log::warn!("TTS speak error: {}", e);
                        let _ = tx.send((
                            "tts.error".to_string(),
                            serde_json::json!({ "error": e.to_string() }),
                        ));
                        return;
                    }
                }
                Err(e) => {
                    log::warn!("TTS engine creation error: {}", e);
                    let _ = tx.send((
                        "tts.error".to_string(),
                        serde_json::json!({ "error": e.to_string() }),
                    ));
                    return;
                }
            }
        }

        let _ = tx.send((
            "tts.finished".to_string(),
            serde_json::json!({
                "id": req.id,
                "reason": "completed",
            }),
        ));
    }));
}
