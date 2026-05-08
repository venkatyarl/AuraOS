//! AuraOS Whisper Companion Daemon
//!
//! Connects to aura-bus, handles whisper.* topics, and forwards
//! transcription requests to whisper-cli.

use aura_bus::client::OptionalBusClient;
use aura_companion_whisper::{WhisperBinary, WhisperConfig, WhisperService};
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("aura-whisper starting...");

    let model_path = std::env::var("AURA_WHISPER_MODEL_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/opt/auraos/models/ggml-tiny.en.bin"));
    let language = std::env::var("AURA_WHISPER_LANGUAGE").unwrap_or_else(|_| "en".to_string());

    let mut bus = OptionalBusClient::connect("aura-whisper");
    bus.subscribe("whisper.transcribe");
    bus.subscribe("whisper.load_model");
    bus.subscribe("whisper.unload_model");
    bus.subscribe("microphone.audio_frame");

    let config = WhisperConfig {
        model_path: model_path.clone(),
        language: language.clone(),
        binary: WhisperBinary::WhisperCpp,
        silence_threshold_ms: 1500,
    };

    let service = WhisperService::new(config).ok();
    let mock_mode = service.is_none();

    if mock_mode {
        log::warn!("whisper-cli not available — mock mode enabled");
    } else {
        log::info!("WhisperService initialized");
    }

    let (result_tx, result_rx) = channel::<(String, serde_json::Value)>();
    let mut current_handle: Option<std::thread::JoinHandle<()>> = None;

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("aura-whisper: SIGTERM received, shutting down");
            break;
        }

        for msg in bus.drain() {
            let topic = msg.topic.as_deref().unwrap_or("");
            let payload = msg.payload.unwrap_or(serde_json::Value::Null);

            match topic {
                "whisper.transcribe" => {
                    let file = payload
                        .get("file")
                        .and_then(|v| v.as_str())
                        .map(PathBuf::from);

                    if current_handle.is_some() {
                        log::warn!("Transcription already in progress, skipping");
                        continue;
                    }

                    let tx = result_tx.clone();
                    if let Some(ref _svc) = service {
                        let Some(ref path) = file else {
                            bus.publish(
                                "whisper.error",
                                serde_json::json!({ "error": "No file provided for transcription" }),
                            );
                            continue;
                        };
                        let path = path.clone();
                        let model_path = model_path.clone();
                        let language = language.clone();
                        current_handle = Some(thread::spawn(move || {
                            let config = WhisperConfig {
                                model_path,
                                language,
                                binary: WhisperBinary::WhisperCpp,
                                silence_threshold_ms: 1500,
                            };
                            match WhisperService::new(config) {
                                Ok(svc) => match svc.transcribe_file(&path) {
                                    Ok(transcript) => {
                                        let _ = tx.send((
                                            "whisper.transcription".to_string(),
                                            serde_json::json!({
                                                "text": transcript.text,
                                                "confidence": transcript.confidence,
                                                "wake_word_triggered": transcript.wake_word_triggered,
                                            }),
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx.send((
                                            "whisper.error".to_string(),
                                            serde_json::json!({ "error": e.to_string() }),
                                        ));
                                    }
                                },
                                Err(e) => {
                                    let _ = tx.send((
                                        "whisper.error".to_string(),
                                        serde_json::json!({ "error": e.to_string() }),
                                    ));
                                }
                            }
                        }));
                    } else {
                        let mock_text = format!(
                            "[mock] Transcribed audio from {:?}",
                            file.as_deref().unwrap_or(&PathBuf::from("unknown"))
                        );
                        bus.publish(
                            "whisper.partial",
                            serde_json::json!({ "text": "[mock] processing..." }),
                        );
                        current_handle = Some(thread::spawn(move || {
                            thread::sleep(Duration::from_millis(500));
                            let _ = tx.send((
                                "whisper.transcription".to_string(),
                                serde_json::json!({
                                    "text": mock_text,
                                    "confidence": 0.95,
                                    "wake_word_triggered": false,
                                }),
                            ));
                        }));
                    }
                }
                "whisper.load_model" => {
                    bus.publish(
                        "whisper.model_loaded",
                        serde_json::json!({ "model": model_path.display().to_string() }),
                    );
                }
                "whisper.unload_model" => {
                    bus.publish("whisper.model_unloaded", serde_json::json!({}));
                }
                "microphone.audio_frame" => {
                    log::debug!("Received audio frame (continuous streaming not yet implemented)");
                }
                _ => {}
            }
        }

        if let Some(ref handle) = current_handle {
            if handle.is_finished() {
                current_handle = None;
            }
        }

        while let Ok((topic, payload)) = result_rx.try_recv() {
            bus.publish(&topic, payload);
        }

        thread::sleep(Duration::from_millis(50));
    }

    log::info!("aura-whisper exited");
}
