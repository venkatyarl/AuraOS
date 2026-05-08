//! AuraOS Audio Intelligence daemon
//!
//! Smart hearing for the OS:
//!   - Wake word detection ("Hey Aura")
//!   - Sound classification (speech, music, doorbell, alarm, etc.)
//!   - Voice biometrics (who is speaking)
//!   - Ambient noise monitoring
//!
//! Bus subscriptions:
//!   audio.intelligence.enable   → start processing
//!   audio.intelligence.disable  → stop processing
//!   companion.listening         → suppress false wake words during TTS
//!
//! Bus publications:
//!   audio.sound_detected        → sound event with classification
//!   audio.wake_word             → "Hey Aura" detected
//!   audio.speaker_identified    → voice match result
//!   audio.noise_level           → ambient noise dB estimate

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_audio_intelligence::{SoundEvent, SoundKind};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Audio Intelligence starting...");

    let mut state = AudioIntelligenceState {
        enabled: true,
        suppress_wake_word_until: 0,
        last_noise_level: 0.0,
    };

    let mut bus = OptionalBusClient::connect("aura-audio-intelligence");
    bus.subscribe("audio.intelligence.enable");
    bus.subscribe("audio.intelligence.disable");
    bus.subscribe("companion.listening");

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!("Audio intelligence ready.");

    let mut tick = 0u64;
    loop {
        // Process bus commands
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req { continue; }
            match msg.topic.as_deref() {
                Some("audio.intelligence.enable") => {
                    state.enabled = true;
                    log::info!("[audio-intel] Enabled");
                }
                Some("audio.intelligence.disable") => {
                    state.enabled = false;
                    log::info!("[audio-intel] Disabled");
                }
                Some("companion.listening") => {
                    // Suppress wake word detection for 3 seconds after companion speaks
                    let now = now_secs();
                    state.suppress_wake_word_until = now + 3;
                    log::debug!("[audio-intel] Wake-word suppressed for 3s (companion speaking)");
                }
                _ => {}
            }
        }

        if state.enabled {
            // Mock sound detection — in reality this would read from microphone
            // and run classification models (Whisper, YAMNet, etc.)
            if tick % 20 == 0 && tick > 0 {
                let event = generate_mock_sound_event(tick);
                if event.kind == SoundKind::Speech {
                    log::info!("[audio-intel] Speech detected (confidence: {:.0}%)", event.confidence * 100.0);
                    bus.publish("audio.sound_detected", serde_json::json!({
                        "kind": "speech",
                        "confidence": event.confidence,
                    }));
                } else if event.kind == SoundKind::Doorbell || event.kind == SoundKind::Alarm {
                    log::info!("[audio-intel] Alert: {:?} detected!", event.kind);
                    bus.publish("audio.sound_detected", serde_json::json!({
                        "kind": format!("{:?}", event.kind),
                        "confidence": event.confidence,
                        "alert": true,
                    }));
                }

                // Mock wake word detection
                let now = now_secs();
                if now > state.suppress_wake_word_until && tick % 60 == 0 {
                    log::info!("[audio-intel] Wake word detected: 'Hey Aura'");
                    bus.publish("audio.wake_word", serde_json::json!({
                        "phrase": "Hey Aura",
                        "confidence": 0.94,
                    }));
                }
            }

            // Mock ambient noise level
            if tick % 10 == 0 {
                let noise = 30.0 + (tick as f32 * 0.1).sin() * 10.0; // 20-40 dB mock
                if (noise - state.last_noise_level).abs() > 5.0 {
                    state.last_noise_level = noise;
                    bus.publish("audio.noise_level", serde_json::json!({
                        "db": noise,
                    }));
                }
            }
        }

        tick += 1;
        if aura_bus::signals::shutdown_requested() {
            log::info!("[audio-intelligence] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

struct AudioIntelligenceState {
    enabled: bool,
    suppress_wake_word_until: u64,
    last_noise_level: f32,
}

fn generate_mock_sound_event(tick: u64) -> SoundEvent {
    let kinds = [
        SoundKind::Speech,
        SoundKind::Silence,
        SoundKind::Music,
        SoundKind::Silence,
        SoundKind::Speech,
        SoundKind::Silence,
    ];
    let kind = kinds[(tick as usize / 20) % kinds.len()];
    SoundEvent {
        timestamp_ns: now_secs() * 1_000_000_000,
        kind,
        confidence: 0.85,
        direction_deg: None,
        duration_ms: 500,
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
