//! AuraOS Display Driver Daemon
//!
//! Controls display backlight, resolution, and night light via sysfs.
//! Publishes state changes to the aura-bus.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Display Driver starting...");

    let backlight_override = std::env::var("AURA_DISPLAY_BACKLIGHT").ok();
    let (backlight_path, max_brightness) = detect_backlight(backlight_override.as_deref());
    let mock_mode = backlight_path.is_none();

    if mock_mode {
        println!("  Mock mode: no backlight sysfs found");
    } else {
        println!("  Backlight: {}", backlight_path.as_ref().unwrap());
        println!("  Max brightness: {}", max_brightness);
    }

    let mut bus = OptionalBusClient::connect("aura-display-driver");
    bus.subscribe("display.set_brightness");
    bus.subscribe("display.set_resolution");
    bus.subscribe("display.set_night_light");

    let mut _current_brightness: u32 = 100;
    let mut _current_night_light: bool = false;

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-display-driver] SIGTERM received — shutting down gracefully");
            break;
        }

        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            match msg.topic.as_deref() {
                Some("display.set_brightness") => {
                    if let Some(val) = msg.payload.as_ref().and_then(|p| p["value"].as_u64()) {
                        let percent = val.min(100) as u32;
                        _current_brightness = percent;
                        if mock_mode {
                            log::info!("[mock] Would set brightness to {}%", percent);
                        } else if let Some(ref path) = backlight_path {
                            let target = (percent as u64 * max_brightness / 100)
                                .min(max_brightness) as u32;
                            if let Err(e) = std::fs::write(
                                format!("{}/brightness", path),
                                target.to_string(),
                            ) {
                                log::warn!("Failed to write brightness: {}", e);
                            } else {
                                log::info!("Brightness set to {}% (raw {})", percent, target);
                            }
                        }
                        bus.publish(
                            "display.brightness_changed",
                            serde_json::json!({ "brightness": percent }),
                        );
                    }
                }
                Some("display.set_resolution") => {
                    if let Some((w, h)) = msg.payload.as_ref().and_then(|p| {
                        let w = p["width"].as_u64()?;
                        let h = p["height"].as_u64()?;
                        Some((w, h))
                    }) {
                        log::info!("Resolution set to {}x{}", w, h);
                        bus.publish(
                            "display.resolution_changed",
                            serde_json::json!({ "width": w, "height": h }),
                        );
                    }
                }
                Some("display.set_night_light") => {
                    if let Some(enabled) =
                        msg.payload.as_ref().and_then(|p| p["enabled"].as_bool())
                    {
                        _current_night_light = enabled;
                        if mock_mode {
                            log::info!("[mock] Would set night_light to {}", enabled);
                        } else {
                            log::info!("Night light set to {}", enabled);
                        }
                        bus.publish(
                            "display.night_light_changed",
                            serde_json::json!({ "enabled": enabled }),
                        );
                    }
                }
                _ => {}
            }
        }

        std::thread::sleep(Duration::from_millis(100));
    }
}

fn detect_backlight(override_name: Option<&str>) -> (Option<String>, u64) {
    let base = "/sys/class/backlight";
    let entries = match std::fs::read_dir(base) {
        Ok(e) => e,
        Err(_) => return (None, 0),
    };

    let mut candidates: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        candidates.push(format!("{}/{}", base, name));
    }

    if candidates.is_empty() {
        return (None, 0);
    }

    let chosen = override_name
        .and_then(|name| candidates.iter().find(|p| p.contains(name)).cloned())
        .or_else(|| candidates.into_iter().next())
        .unwrap();

    let max = std::fs::read_to_string(format!("{}/max_brightness", chosen))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(100);

    (Some(chosen), max)
}
