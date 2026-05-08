//! AuraOS Camera Driver daemon
//!
//! V4L2 video capture with synthetic mock fallback.
//! Publishes frames to aura-bus.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Camera Driver starting...");

    let device_override = std::env::var("AURA_CAMERA_DEVICE").ok();
    let fps: u32 = std::env::var("AURA_CAMERA_FPS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);

    let mut bus = OptionalBusClient::connect("aura-camera");
    bus.subscribe("camera.enable");
    bus.subscribe("camera.disable");
    bus.subscribe("camera.capture");
    bus.subscribe("vision.frame_request");

    let mut state = CameraState {
        enabled: true,
        mock_mode: true,
        device: None,
        fps,
        frame_count: 0,
        width: 320,
        height: 240,
    };

    // Scan for devices
    if let Some(ref dev) = device_override {
        println!("  Device override: {}", dev);
        state.device = Some(dev.clone());
        state.mock_mode = false;
        bus.publish(
            "camera.connected",
            serde_json::json!({ "device": dev, "name": "override" }),
        );
    } else {
        let devices = scan_v4l2_devices();
        if !devices.is_empty() {
            println!("  Found {} V4L2 device(s)", devices.len());
            for dev in &devices {
                println!("    {}", dev);
            }
            state.device = Some(devices[0].clone());
            state.mock_mode = false;
            bus.publish(
                "camera.connected",
                serde_json::json!({ "device": &devices[0], "name": "V4L2" }),
            );
        } else {
            println!("  No camera found — running in mock mode");
            bus.publish(
                "camera.connected",
                serde_json::json!({ "device": "mock", "mock": true }),
            );
        }
    }

    if bus.is_connected() {
        println!("  Bus: connected");
    }

    println!("Camera driver ready. FPS: {}", state.fps);

    let frame_interval = Duration::from_millis(1000 / state.fps as u64);
    let mut last_frame = std::time::Instant::now();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-camera] SIGTERM received — shutting down");
            break;
        }

        // Process bus messages
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            match msg.topic.as_deref() {
                Some("camera.enable") => {
                    state.enabled = true;
                    log::info!("[camera] Enabled");
                }
                Some("camera.disable") => {
                    state.enabled = false;
                    log::info!("[camera] Disabled");
                }
                Some("camera.capture") | Some("vision.frame_request") => {
                    if let Err(e) = publish_frame(&mut bus, &mut state) {
                        log::warn!("[camera] Failed to publish frame: {}", e);
                    }
                }
                _ => {}
            }
        }

        // Continuous capture if enabled
        if state.enabled && last_frame.elapsed() >= frame_interval {
            last_frame = std::time::Instant::now();
            if let Err(e) = publish_frame(&mut bus, &mut state) {
                log::warn!("[camera] Failed to publish frame: {}", e);
            }
        }

        std::thread::sleep(Duration::from_millis(10));
    }

    bus.publish(
        "camera.disconnected",
        serde_json::json!({ "reason": "shutdown" }),
    );
    println!("Camera driver stopped.");
}

struct CameraState {
    enabled: bool,
    mock_mode: bool,
    device: Option<String>,
    fps: u32,
    frame_count: u64,
    width: u32,
    height: u32,
}

#[cfg(target_os = "linux")]
fn scan_v4l2_devices() -> Vec<String> {
    std::fs::read_dir("/dev")
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("video") {
                Some(format!("/dev/{}", name))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(not(target_os = "linux"))]
fn scan_v4l2_devices() -> Vec<String> {
    log::info!("V4L2 not available on this platform");
    vec![]
}

fn publish_frame(bus: &mut OptionalBusClient, state: &mut CameraState) -> Result<(), String> {
    state.frame_count += 1;
    let timestamp_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;

    let payload = if state.mock_mode {
        let frame_data = generate_mock_frame(state.width, state.height, state.frame_count);
        serde_json::json!({
            "device_id": 0,
            "width": state.width,
            "height": state.height,
            "format": "RGB24",
            "timestamp_ns": timestamp_ns,
            "frame_count": state.frame_count,
            "mock": true,
            "data": frame_data,
        })
    } else {
        serde_json::json!({
            "device_id": 0,
            "width": state.width,
            "height": state.height,
            "format": "YUYV",
            "timestamp_ns": timestamp_ns,
            "frame_count": state.frame_count,
            "mock": false,
            "device": state.device.as_deref().unwrap_or("unknown"),
        })
    };

    bus.publish("camera.frame", payload);
    Ok(())
}

fn generate_mock_frame(width: u32, height: u32, frame_count: u64) -> Vec<u8> {
    let mut data = vec![0u8; (width * height * 3) as usize];
    let rect_w = width / 4;
    let rect_h = height / 4;
    let max_x = width.saturating_sub(rect_w);
    let x = ((frame_count * 2) % max_x.max(1) as u64) as u32;
    let y = (height - rect_h) / 2;

    // Dark gray background
    for chunk in data.chunks_exact_mut(3) {
        chunk[0] = 32;
        chunk[1] = 32;
        chunk[2] = 32;
    }

    let r = ((frame_count * 3) % 256) as u8;
    let g = ((frame_count * 5) % 256) as u8;
    let b = ((frame_count * 7) % 256) as u8;

    for row in y..y.saturating_add(rect_h).min(height) {
        for col in x..x.saturating_add(rect_w).min(width) {
            let idx = ((row * width + col) * 3) as usize;
            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
        }
    }

    data
}
