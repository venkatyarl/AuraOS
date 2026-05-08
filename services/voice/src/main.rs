//! AuraOS Voice-Native OS Service
//!
//! Orchestrates wake word detection → STT → intent → action → TTS
//! via the Aura bus. Blocking thread-per-service architecture.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::{BusMsg, BusOp};
use aura_voice::{now_secs, VoicePipeline, VoiceState, WakeEvent};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("aura-voice starting...");

    let mut bus = OptionalBusClient::connect("aura-voice");

    // Core subscriptions
    bus.subscribe("microphone.audio_frame");
    bus.subscribe("audio.capture.available");
    bus.subscribe("voice.wake_detected");
    bus.subscribe("whisper.transcription");
    bus.subscribe("whisper.error");
    bus.subscribe("intent.detected");
    bus.subscribe("intent.failed");
    bus.subscribe("action.completed");
    bus.subscribe("action.failed");
    bus.subscribe("tts.finished");
    bus.subscribe("tts.completed");
    bus.subscribe("tts.error");

    // Request topics
    bus.subscribe("voice.enable");
    bus.subscribe("voice.disable");
    bus.subscribe("voice.command");
    bus.subscribe("voice.status");

    log::info!(
        "Voice service ready. Bus: {}",
        if bus.is_connected() { "connected" } else { "standalone" }
    );

    let mut pipeline = VoicePipeline::new();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("aura-voice: SIGTERM received, shutting down");
            break;
        }

        for msg in bus.drain() {
            handle_message(&mut bus, &mut pipeline, msg);
        }

        pipeline.try_leave_cooldown();
        thread::sleep(Duration::from_millis(50));
    }

    log::info!("aura-voice exited");
}

fn handle_message(
    bus: &mut OptionalBusClient,
    pipeline: &mut VoicePipeline,
    msg: BusMsg,
) {
    let topic = msg.topic.as_deref().unwrap_or("");
    let payload = msg.payload.clone().unwrap_or(serde_json::Value::Null);

    match topic {
        // ═══════════════════════════════════════════════════════════════════════
        // Audio input
        // ═══════════════════════════════════════════════════════════════════════
        "microphone.audio_frame" => {
            let samples = payload
                .get("samples")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_f64().map(|f| f as f32))
                        .collect::<Vec<f32>>()
                })
                .unwrap_or_default();

            match &pipeline.state {
                VoiceState::Idle => {
                    match pipeline.wake_detector.process_frame(&samples) {
                        WakeEvent::WakeDetected => {
                            log::info!("[voice] Wake word detected!");
                            if pipeline
                                .transition(VoiceState::Listening {
                                    started_at: now_secs(),
                                })
                                .is_some()
                            {
                                bus.publish(
                                    "voice.wake_detected",
                                    serde_json::json!({
                                        "timestamp": now_secs(),
                                        "confidence": 0.85,
                                    }),
                                );
                                bus.publish(
                                    "voice.listening",
                                    serde_json::json!({
                                        "reason": "wake_word",
                                        "started_at": now_secs(),
                                    }),
                                );
                                bus.publish(
                                    "voice.state_changed",
                                    serde_json::json!({
                                        "from": "idle",
                                        "to": "listening",
                                    }),
                                );
                            }
                        }
                        _ => {}
                    }
                }
                VoiceState::Listening { .. } => {
                    if pipeline.accumulate_audio(&samples) {
                        // End of speech
                        log::info!("[voice] End of speech, sending to STT");
                        match pipeline.save_audio_to_wav() {
                            Ok(path) => {
                                bus.publish(
                                    "whisper.transcribe",
                                    serde_json::json!({
                                        "file": path.display().to_string(),
                                        "language": "en",
                                    }),
                                );
                                pipeline.transition(VoiceState::Processing {
                                    transcript: String::new(),
                                });
                                bus.publish(
                                    "voice.state_changed",
                                    serde_json::json!({
                                        "from": "listening",
                                        "to": "processing",
                                    }),
                                );
                            }
                            Err(e) => {
                                log::warn!("[voice] Failed to save audio: {}", e);
                                bus.publish(
                                    "voice.error",
                                    serde_json::json!({
                                        "stage": "audio_save",
                                        "error": e.to_string(),
                                    }),
                                );
                                pipeline.reset_audio();
                                pipeline.transition(VoiceState::Idle);
                                bus.publish(
                                    "voice.state_changed",
                                    serde_json::json!({
                                        "from": "listening",
                                        "to": "idle",
                                        "reason": "error",
                                    }),
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        "audio.capture.available" => {
            log::debug!("[voice] Audio capture available: {:?}", payload);
        }

        // ═══════════════════════════════════════════════════════════════════════
        // Whisper (STT) results
        // ═══════════════════════════════════════════════════════════════════════
        "whisper.transcription" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                let text = payload
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                log::info!("[voice] Transcript: {}", text);
                bus.publish(
                    "voice.transcript",
                    serde_json::json!({
                        "text": &text,
                        "confidence": payload.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.8),
                    }),
                );

                if let Some(cmd) = pipeline.command_library.match_command(&text) {
                    log::info!(
                        "[voice] Command matched: {} (conf: {:.0}%)",
                        cmd.topic,
                        cmd.confidence * 100.0
                    );
                    bus.publish(
                        "voice.intent_matched",
                        serde_json::json!({
                            "command": text,
                            "topic": &cmd.topic,
                            "confidence": cmd.confidence,
                        }),
                    );
                    pipeline.pending_response_key = Some(cmd.topic.clone());
                    bus.publish("action.execute", cmd.payload);
                    // Stay in Processing until action result arrives
                } else {
                    // Fallback to intent parser
                    bus.publish(
                        "intent.parse",
                        serde_json::json!({
                            "text": text,
                            "source": "voice",
                        }),
                    );
                }
            }
        }

        "whisper.error" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                let error = payload
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("STT failed");
                log::warn!("[voice] STT error: {}", error);
                bus.publish(
                    "voice.error",
                    serde_json::json!({ "stage": "stt", "error": error }),
                );
                pipeline.pending_response_key = None;
                pipeline.transition(VoiceState::Idle);
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "processing",
                        "to": "idle",
                        "reason": "error",
                    }),
                );
            }
        }

        // ═══════════════════════════════════════════════════════════════════════
        // Intent parser results
        // ═══════════════════════════════════════════════════════════════════════
        "intent.detected" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                let action = payload
                    .get("action")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                log::info!("[voice] Intent detected: {}", action);

                pipeline.pending_response_key = Some(action.to_string());
                bus.publish(
                    "action.execute",
                    serde_json::json!({
                        "kind": "bus_message",
                        "topic": action,
                        "payload": payload,
                    }),
                );
                // Stay in Processing until action result arrives
            }
        }

        "intent.failed" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                log::info!("[voice] Intent not recognized");
                let resp = "I didn't understand that.";
                pipeline.pending_response_key = None;
                pipeline.transition(VoiceState::Responding {
                    response: resp.into(),
                });
                bus.publish(
                    "voice.responding",
                    serde_json::json!({
                        "reason": "intent_failed",
                        "response": resp,
                    }),
                );
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "processing",
                        "to": "responding",
                    }),
                );
                bus.publish(
                    "tts.speak",
                    serde_json::json!({
                        "text": resp,
                        "priority": "interrupt",
                    }),
                );
            }
        }

        // ═══════════════════════════════════════════════════════════════════════
        // Action runtime results
        // ═══════════════════════════════════════════════════════════════════════
        "action.completed" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                let key = pipeline.pending_response_key.take().unwrap_or_default();
                let resp = pipeline.response_generator.format_result(&key, &payload);
                log::info!("[voice] Action completed: {}", resp);
                pipeline.transition(VoiceState::Responding {
                    response: resp.clone(),
                });
                bus.publish(
                    "voice.responding",
                    serde_json::json!({
                        "reason": "action_completed",
                        "response": &resp,
                    }),
                );
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "processing",
                        "to": "responding",
                    }),
                );
                bus.publish(
                    "tts.speak",
                    serde_json::json!({
                        "text": resp,
                        "priority": "interrupt",
                    }),
                );
            }
        }

        "action.failed" => {
            if let VoiceState::Processing { .. } = &pipeline.state {
                let error = payload
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Action failed");
                log::warn!("[voice] Action failed: {}", error);
                pipeline.pending_response_key = None;
                let resp = format!("Sorry, {}", error);
                pipeline.transition(VoiceState::Responding {
                    response: resp.clone(),
                });
                bus.publish(
                    "voice.responding",
                    serde_json::json!({
                        "reason": "action_failed",
                        "response": &resp,
                    }),
                );
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "processing",
                        "to": "responding",
                    }),
                );
                bus.publish(
                    "tts.speak",
                    serde_json::json!({
                        "text": resp,
                        "priority": "interrupt",
                    }),
                );
            }
        }

        // ═══════════════════════════════════════════════════════════════════════
        // TTS lifecycle
        // ═══════════════════════════════════════════════════════════════════════
        "tts.finished" | "tts.completed" => {
            if let VoiceState::Responding { .. } = &pipeline.state {
                log::info!("[voice] TTS finished, entering cooldown");
                pipeline.transition(VoiceState::Cooldown);
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "responding",
                        "to": "cooldown",
                    }),
                );
            }
        }

        "tts.error" => {
            if let VoiceState::Responding { .. } = &pipeline.state {
                log::warn!("[voice] TTS error");
                pipeline.transition(VoiceState::Cooldown);
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "responding",
                        "to": "cooldown",
                        "reason": "tts_error",
                    }),
                );
            }
        }

        // ═══════════════════════════════════════════════════════════════════════
        // Service requests
        // ═══════════════════════════════════════════════════════════════════════
        "voice.enable" => {
            pipeline.wake_detector.enabled = true;
            log::info!("[voice] Wake detection enabled");
            if msg.op == BusOp::Req {
                if let Some(id) = msg.id {
                    bus.reply_ok(&id, serde_json::json!({ "enabled": true }));
                }
            }
            bus.publish(
                "voice.state_changed",
                serde_json::json!({ "to": "idle" }),
            );
        }

        "voice.disable" => {
            pipeline.wake_detector.enabled = false;
            log::info!("[voice] Wake detection disabled");
            if msg.op == BusOp::Req {
                if let Some(id) = msg.id {
                    bus.reply_ok(&id, serde_json::json!({ "enabled": false }));
                }
            }
            pipeline.transition(VoiceState::Idle);
            bus.publish(
                "voice.state_changed",
                serde_json::json!({ "to": "disabled" }),
            );
        }

        "voice.command" => {
            let text = payload
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            if msg.op == BusOp::Req {
                if let Some(id) = msg.id {
                    bus.reply_ok(
                        &id,
                        serde_json::json!({ "received": true, "text": &text }),
                    );
                }
            }

            if !text.is_empty() {
                // Direct text command — bypass listening/STT
                log::info!("[voice] Direct command: {}", text);
                bus.publish(
                    "voice.listening",
                    serde_json::json!({
                        "reason": "push_to_talk",
                        "text": &text,
                    }),
                );
                pipeline.transition(VoiceState::Processing {
                    transcript: text.clone(),
                });
                bus.publish(
                    "voice.transcript",
                    serde_json::json!({
                        "text": &text,
                        "confidence": 1.0,
                        "source": "direct",
                    }),
                );

                if let Some(cmd) = pipeline.command_library.match_command(&text) {
                    bus.publish(
                        "voice.intent_matched",
                        serde_json::json!({
                            "command": text,
                            "topic": &cmd.topic,
                            "confidence": cmd.confidence,
                        }),
                    );
                    pipeline.pending_response_key = Some(cmd.topic.clone());
                    bus.publish("action.execute", cmd.payload);
                } else {
                    bus.publish(
                        "intent.parse",
                        serde_json::json!({
                            "text": text,
                            "source": "voice.direct",
                        }),
                    );
                }
            } else {
                // Push-to-talk with no text: start listening for speech
                pipeline.transition(VoiceState::Listening {
                    started_at: now_secs(),
                });
                bus.publish(
                    "voice.listening",
                    serde_json::json!({ "reason": "push_to_talk" }),
                );
                bus.publish(
                    "voice.state_changed",
                    serde_json::json!({
                        "from": "idle",
                        "to": "listening",
                    }),
                );
            }
        }

        "voice.status" => {
            let state_str = pipeline.state.to_string();
            let resp = serde_json::json!({
                "state": state_str,
                "wake_enabled": pipeline.wake_detector.enabled,
                "sensitivity": pipeline.wake_detector.sensitivity,
            });
            if msg.op == BusOp::Req {
                if let Some(id) = msg.id {
                    bus.reply_ok(&id, resp);
                }
            } else {
                bus.publish("voice.status", resp);
            }
        }

        _ => {}
    }
}
