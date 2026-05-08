//! AuraOS Vision daemon
//!
//! AI-powered visual intelligence from the camera:
//!   - Face detection & recognition
//!   - Gesture recognition
//!   - Person counting (privacy mode)
//!   - Attention tracking
//!
//! Bus subscriptions:
//!   vision.enable        → start camera processing
//!   vision.disable       → stop camera processing
//!   vision.set_mode      → change processing mode (full, privacy, off)
//!
//! Bus publications:
//!   vision.faces_detected    → faces found in frame
//!   vision.user_recognized   → face matched to enrolled user
//!   vision.gesture           → hand gesture detected
//!   vision.attention         → user attention state changed
//!   vision.people_count      → number of people in frame
//!   biometric.auth_request   → forward face match to user-manager

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_vision::{VisionFrame, DetectedFace, AttentionState};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Vision starting...");

    let mut state = VisionState {
        enabled: true,
        mode: VisionMode::Full,
        last_faces: Vec::new(),
        last_attention: AttentionState::Gone,
        frame_count: 0,
    };

    let mut bus = OptionalBusClient::connect("aura-vision");
    bus.subscribe("vision.enable");
    bus.subscribe("vision.disable");
    bus.subscribe("vision.set_mode");

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!("Vision daemon ready.");

    let mut tick = 0u64;
    loop {
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req { continue; }
            match msg.topic.as_deref() {
                Some("vision.enable") => {
                    state.enabled = true;
                    log::info!("[vision] Enabled");
                }
                Some("vision.disable") => {
                    state.enabled = false;
                    log::info!("[vision] Disabled");
                }
                Some("vision.set_mode") => {
                    if let Some(p) = &msg.payload {
                        if let Some(mode_str) = p.get("mode").and_then(|v| v.as_str()) {
                            state.mode = match mode_str {
                                "privacy" => VisionMode::Privacy,
                                "full" => VisionMode::Full,
                                _ => VisionMode::Full,
                            };
                            log::info!("[vision] Mode set to {:?}", state.mode);
                        }
                    }
                }
                _ => {}
            }
        }

        if state.enabled {
            // Mock frame processing — in reality this would capture camera frames
            // and run ML models (face detection, pose estimation, etc.)
            if tick % 5 == 0 {
                let frame = generate_mock_frame(tick, &state.mode);
                state.frame_count += 1;

                // Person count (works in all modes)
                let people_count = frame.faces.len() as u8;
                if people_count != state.last_faces.len() as u8 {
                    bus.publish("vision.people_count", serde_json::json!({
                        "count": people_count,
                        "primary_user_present": frame.primary_user_present,
                    }));
                }

                // Face detection and recognition (only in full mode)
                if state.mode == VisionMode::Full {
                    for face in &frame.faces {
                        if let Some(ref identity) = face.identity {
                            log::info!("[vision] Recognized user {} (confidence: {:.0}%)",
                                identity.name, face.confidence * 100.0);

                            // Forward to biometric → user-manager auth flow
                            bus.publish("biometric.auth_request", serde_json::json!({
                                "user_id": identity.user_id.to_string(),
                                "method": "face",
                                "confidence": face.confidence,
                            }));

                            bus.publish("vision.user_recognized", serde_json::json!({
                                "user_id": identity.user_id,
                                "name": identity.name,
                                "confidence": face.confidence,
                                "bounds": face.bounds,
                            }));
                        } else {
                            bus.publish("vision.faces_detected", serde_json::json!({
                                "count": frame.faces.len(),
                                "confidence": face.confidence,
                                "bounds": face.bounds,
                            }));
                        }
                    }

                    // Attention tracking
                    if frame.attention != state.last_attention {
                        state.last_attention = frame.attention.clone();
                        bus.publish("vision.attention", serde_json::json!({
                            "state": format!("{:?}", frame.attention),
                        }));
                    }

                    // Gestures
                    for gesture in &frame.gestures {
                        log::info!("[vision] Gesture: {:?} → {:?} (confidence: {:.0}%)",
                            gesture.gesture, gesture.action, gesture.confidence * 100.0);
                        bus.publish("vision.gesture", serde_json::json!({
                            "gesture": format!("{:?}", gesture.gesture),
                            "action": format!("{:?}", gesture.action),
                            "confidence": gesture.confidence,
                        }));
                    }
                }

                state.last_faces = frame.faces.clone();
            }
        }

        tick += 1;
        if aura_bus::signals::shutdown_requested() {
            log::info!("[vision] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

struct VisionState {
    enabled: bool,
    mode: VisionMode,
    last_faces: Vec<DetectedFace>,
    last_attention: AttentionState,
    frame_count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisionMode {
    Full,
    Privacy, // Only person count, no face detection
}

fn generate_mock_frame(tick: u64, mode: &VisionMode) -> VisionFrame {
    use aura_vision::{DetectedFace, RecognizedGesture, SceneContext, FaceIdentity, HandGesture, GestureAction, Environment, Lighting};

    let ts = now_secs() * 1_000_000_000;

    let faces = if *mode == VisionMode::Full && tick % 30 == 0 {
        vec![DetectedFace {
            id: 1,
            bounds: (0.35, 0.25, 0.3, 0.4),
            confidence: 0.91,
            identity: Some(FaceIdentity {
                user_id: "1".to_string(),
                name: "Aura".to_string(),
                confidence: 0.88,
            }),
            emotion: None,
            gaze_direction: Some((0.1, -0.05)),
            eyes_open: true,
            mouth_open: false,
        }]
    } else if *mode == VisionMode::Full && tick % 15 == 0 {
        vec![DetectedFace {
            id: 1,
            bounds: (0.35, 0.25, 0.3, 0.4),
            confidence: 0.75,
            identity: None,
            emotion: None,
            gaze_direction: None,
            eyes_open: true,
            mouth_open: false,
        }]
    } else {
        vec![]
    };

    let gestures = if *mode == VisionMode::Full && tick % 50 == 0 {
        vec![RecognizedGesture {
            gesture: HandGesture::Wave,
            action: GestureAction::DismissNotification,
            confidence: 0.82,
        }]
    } else {
        vec![]
    };

    let people_count = if faces.is_empty() { 0 } else { 1 };

    VisionFrame {
        timestamp_ns: ts,
        faces,
        hands: vec![],
        gestures,
        scene: SceneContext {
            environment: Environment::Desk,
            lighting: Lighting { brightness: 0.7, color_temp_k: 5500, natural_light: true },
            objects: vec![],
        },
        people_count,
        primary_user_present: people_count > 0,
        attention: if people_count > 0 { AttentionState::Focused } else { AttentionState::Away },
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
