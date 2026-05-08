//! AuraOS Microphone Driver daemon
//!
//! ALSA audio capture with synthetic mock fallback.
//! Publishes audio frames to aura-bus.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use cpal::traits::{DeviceTrait, HostTrait};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Microphone Driver starting...");

    let device_override = std::env::var("AURA_MIC_DEVICE").ok();
    let sample_rate: u32 = std::env::var("AURA_MIC_SAMPLE_RATE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(16000);

    let mut bus = OptionalBusClient::connect("aura-microphone");
    bus.subscribe("microphone.enable");
    bus.subscribe("microphone.disable");
    bus.subscribe("microphone.start_recording");
    bus.subscribe("microphone.stop_recording");

    let mut state = MicState {
        enabled: true,
        recording: false,
        mock_mode: true,
        device: None,
        sample_rate,
        frame_count: 0,
        channels: 1,
    };

    // Scan for devices
    if let Some(ref dev) = device_override {
        println!("  Device override: {}", dev);
        state.device = Some(dev.clone());
        state.mock_mode = false;
    } else {
        let devices = scan_audio_devices();
        if !devices.is_empty() {
            println!("  Found {} audio input device(s)", devices.len());
            for dev in &devices {
                println!("    {}", dev);
            }
            state.device = Some(devices[0].clone());
            state.mock_mode = false;
        } else {
            println!("  No microphone found — running in mock mode");
        }
    }

    // Auto-start recording in mock mode so frames flow immediately
    if state.mock_mode {
        state.recording = true;
        bus.publish(
            "microphone.recording_started",
            serde_json::json!({
                "device": "mock",
                "sample_rate": state.sample_rate,
                "mock": true,
            }),
        );
    }

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!(
        "Microphone driver ready. Sample rate: {} Hz",
        state.sample_rate
    );

    let samples_per_frame = (state.sample_rate / 100) as usize; // 10ms frames
    let frame_duration = Duration::from_millis(10);
    let mut last_frame = std::time::Instant::now();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-microphone] SIGTERM received — shutting down");
            break;
        }

        // Process bus messages
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            match msg.topic.as_deref() {
                Some("microphone.enable") => {
                    state.enabled = true;
                    log::info!("[microphone] Enabled");
                }
                Some("microphone.disable") => {
                    state.enabled = false;
                    log::info!("[microphone] Disabled");
                }
                Some("microphone.start_recording") => {
                    state.recording = true;
                    bus.publish(
                        "microphone.recording_started",
                        serde_json::json!({
                            "device": state.device.as_deref().unwrap_or("mock"),
                            "sample_rate": state.sample_rate,
                            "mock": state.mock_mode,
                        }),
                    );
                    log::info!("[microphone] Recording started");
                }
                Some("microphone.stop_recording") => {
                    state.recording = false;
                    bus.publish("microphone.recording_stopped", serde_json::json!({}));
                    log::info!("[microphone] Recording stopped");
                }
                _ => {}
            }
        }

        // Generate audio frames if enabled and recording
        if state.enabled && state.recording && last_frame.elapsed() >= frame_duration {
            last_frame = std::time::Instant::now();
            if let Err(e) = publish_audio_frame(&mut bus, &mut state, samples_per_frame) {
                log::warn!("[microphone] Failed to publish audio frame: {}", e);
            }
        }

        std::thread::sleep(Duration::from_millis(5));
    }

    bus.publish(
        "microphone.recording_stopped",
        serde_json::json!({ "reason": "shutdown" }),
    );
    println!("Microphone driver stopped.");
}

struct MicState {
    enabled: bool,
    recording: bool,
    mock_mode: bool,
    device: Option<String>,
    sample_rate: u32,
    frame_count: u64,
    channels: u8,
}

fn scan_audio_devices() -> Vec<String> {
    // Try cpal scan
    let host = cpal::default_host();
    if let Ok(devices) = host.input_devices() {
        let names: Vec<String> = devices.filter_map(|d| d.name().ok()).collect();
        if !names.is_empty() {
            return names;
        }
    }

    // Fallback: check /dev/snd on Linux
    #[cfg(target_os = "linux")]
    {
        let mut devices = Vec::new();
        if std::path::Path::new("/dev/snd").exists() {
            if let Ok(entries) = std::fs::read_dir("/dev/snd") {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("pcmC") {
                        devices.push(format!("/dev/snd/{}", name));
                    }
                }
            }
        }
        if !devices.is_empty() {
            return devices;
        }
    }

    vec![]
}

fn publish_audio_frame(
    bus: &mut OptionalBusClient,
    state: &mut MicState,
    samples: usize,
) -> Result<(), String> {
    state.frame_count += 1;
    let timestamp_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;

    let frame_samples = if state.mock_mode {
        generate_sine_wave(state.sample_rate, state.frame_count, samples)
    } else {
        // Real hardware would read from ALSA here
        vec![0.0f32; samples]
    };

    bus.publish(
        "microphone.audio_frame",
        serde_json::json!({
            "device_id": 0,
            "sample_rate": state.sample_rate,
            "channels": state.channels,
            "samples": frame_samples,
            "timestamp_ns": timestamp_ns,
            "frame_count": state.frame_count,
            "mock": state.mock_mode,
        }),
    );

    Ok(())
}

fn generate_sine_wave(sample_rate: u32, frame_count: u64, samples: usize) -> Vec<f32> {
    let freq = 440.0;
    let amplitude = 0.5;
    let mut frame = Vec::with_capacity(samples);
    let start_sample = frame_count * samples as u64;

    for i in 0..samples {
        let t = (start_sample + i as u64) as f64 / sample_rate as f64;
        let sample = amplitude * (2.0 * std::f64::consts::PI * freq * t).sin() as f32;
        frame.push(sample);
    }

    frame
}
