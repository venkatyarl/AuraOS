use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-display] Starting...");

    let _display_config = std::env::var("AURA_DISPLAY_CONFIG")
        .unwrap_or_else(|_| "/etc/auraos/display.json".to_string());

    let state = Arc::new(Mutex::new(DisplayState::new()));

    // Probe displays and backlights on startup
    {
        let mut s = state.lock().unwrap();
        s.probe_displays();
        s.probe_backlights();
        info!("Displays: {}, Backlights: {}", s.displays.len(), s.backlights.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Main loop — night light, auto-brightness
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-display] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(5));
        let mut s = state.lock().unwrap();
        if s.auto_brightness {
            s.apply_auto_brightness();
        }
        s.apply_night_light();
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Display {
    id: String,
    name: String,
    width: u32,
    height: u32,
    refresh_hz: u32,
    scale_factor: f32,
    primary: bool,
    connected: bool,
    modes: Vec<DisplayMode>,
}

#[derive(Debug, Clone)]
struct DisplayMode {
    width: u32,
    height: u32,
    refresh_hz: u32,
}

struct DisplayState {
    displays: Vec<Display>,
    backlights: Vec<BacklightInfo>,
    night_light_enabled: bool,
    night_light_temperature: u32,
    auto_brightness: bool,
    ambient_light: f32, // 0.0–1.0, simulated
}

struct BacklightInfo {
    name: String,
    backlight: aura_power::Backlight,
}

impl DisplayState {
    fn new() -> Self {
        Self {
            displays: vec![],
            backlights: vec![],
            night_light_enabled: false,
            night_light_temperature: 4000,
            auto_brightness: false,
            ambient_light: 0.5,
        }
    }

    fn probe_displays(&mut self) {
        log::debug!("Probing displays");
        if std::path::Path::new("/sys/class/drm").exists() {
            if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("card") && name.contains("-") {
                        self.read_drm_connector(&name, &entry.path());
                    }
                }
            }
        }

        if self.displays.is_empty() {
            self.displays.push(Display {
                id: "mock-dp-1".to_string(),
                name: "Mock Display".to_string(),
                width: 1920,
                height: 1080,
                refresh_hz: 60,
                scale_factor: 1.0,
                primary: true,
                connected: true,
                modes: vec![DisplayMode { width: 1920, height: 1080, refresh_hz: 60 }],
            });
        }
    }

    fn read_drm_connector(&mut self, name: &str, path: &std::path::Path) {
        let status_path = path.join("status");
        let Ok(status) = std::fs::read_to_string(&status_path) else { return };
        let connected = status.trim() == "connected";

        // Read available modes
        let mut modes = vec![];
        let modes_path = path.join("modes");
        if let Ok(content) = std::fs::read_to_string(&modes_path) {
            for line in content.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    if let (Ok(w), Ok(h)) = (parts[0].parse(), parts[1].parse()) {
                        let refresh = parts[2].trim_end_matches("Hz").parse().unwrap_or(60);
                        modes.push(DisplayMode { width: w, height: h, refresh_hz: refresh });
                    }
                }
            }
        }

        // Read EDID for better name
        let edid_name = path.file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.split('-').nth(1).unwrap_or(n).to_uppercase())
            .unwrap_or_else(|| name.replace("card0-", "").to_uppercase());

        let (width, height, refresh) = modes.first()
            .map(|m| (m.width, m.height, m.refresh_hz))
            .unwrap_or((1920, 1080, 60));

        self.displays.push(Display {
            id: name.to_string(),
            name: edid_name,
            width,
            height,
            refresh_hz: refresh,
            scale_factor: 1.0,
            primary: self.displays.is_empty(),
            connected,
            modes,
        });
    }

    fn probe_backlights(&mut self) {
        for bl in aura_power::Backlight::enumerate() {
            self.backlights.push(BacklightInfo {
                name: bl.name().to_string(),
                backlight: bl,
            });
        }
    }

    fn set_brightness(&mut self, percent: u8) {
        log::debug!("Setting brightness to {}%", percent);
        let percent = percent.clamp(0, 100);
        for bl in &self.backlights {
            if let Err(e) = bl.backlight.set_percent(percent) {
                log::warn!("Failed to set brightness for {}: {}", bl.name, e);
            } else {
                info!("Brightness for {} set to {}%", bl.name, percent);
            }
        }

        // Publish brightness change on bus
        let _ = publish_bus("power.brightness_changed", &serde_json::json!({
            "brightness": percent as f32 / 100.0,
        }));
    }

    fn apply_auto_brightness(&mut self) {
        // Simple heuristic: brighter ambient = higher brightness
        // In real implementation: read ambient light sensor
        let target = (self.ambient_light * 100.0) as u8;
        for bl in &self.backlights {
            let current = bl.backlight.percent().unwrap_or(50);
            if (current as i16 - target as i16).abs() > 5 {
                let _ = bl.backlight.set_percent(target);
            }
        }
    }

    fn toggle_night_light(&mut self) {
        self.night_light_enabled = !self.night_light_enabled;
        info!("Night light: {}", if self.night_light_enabled { "ON" } else { "OFF" });
        self.apply_night_light();
    }

    fn apply_night_light(&mut self) {
        if !self.night_light_enabled {
            return;
        }
        info!("Applying night light at {}K", self.night_light_temperature);
        // In real implementation: adjust gamma ramps via DRM
    }

    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "displays": self.displays.iter().map(|d| serde_json::json!({
                "id": d.id,
                "name": d.name,
                "resolution": format!("{}x{}", d.width, d.height),
                "refresh_hz": d.refresh_hz,
                "scale": d.scale_factor,
                "primary": d.primary,
                "connected": d.connected,
                "modes": d.modes.iter().map(|m| serde_json::json!({
                    "width": m.width,
                    "height": m.height,
                    "refresh_hz": m.refresh_hz,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "backlights": self.backlights.iter().map(|b| serde_json::json!({
                "name": b.name,
                "percent": b.backlight.percent(),
                "max": b.backlight.max(),
            })).collect::<Vec<_>>(),
            "night_light": {
                "enabled": self.night_light_enabled,
                "temperature": self.night_light_temperature,
            },
            "auto_brightness": self.auto_brightness,
        })
    }
}

fn subscribe_bus(state: Arc<Mutex<DisplayState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["display.*", "power.*"]});
            let _ = writeln!(&stream, "{}", sub);

            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) {
                            handle_message(&msg, &state);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        Err(_) => log::warn!("Bus not available, running standalone"),
    }
}

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<DisplayState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("display.set_brightness") => {
            if let Some(level) = data.get("level").and_then(|v| v.as_f64()) {
                let mut s = state.lock().unwrap();
                s.set_brightness((level * 100.0) as u8);
            }
        }
        Some("display.adjust_brightness") => {
            if let Some(delta) = data.get("delta").and_then(|v| v.as_f64()) {
                let mut s = state.lock().unwrap();
                let current = s.backlights.first()
                    .and_then(|b| b.backlight.percent())
                    .unwrap_or(50);
                let new_level = (current as f32 + delta as f32 * 100.0).clamp(0.0, 100.0) as u8;
                s.set_brightness(new_level);
            }
        }
        Some("display.toggle_night_light") => {
            let mut s = state.lock().unwrap();
            s.toggle_night_light();
        }
        Some("display.status") => {
            let s = state.lock().unwrap();
            let _ = publish_reply(msg, &s.to_json());
        }
        Some("power.battery_low") => {
            info!("Battery low — dimming display");
            let mut s = state.lock().unwrap();
            s.set_brightness(30);
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "display.reply", "data": data});
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}

fn publish_bus(topic: &str, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let msg = serde_json::json!({"topic": topic, "data": data});
        writeln!(&stream, "{}", msg)?;
    }
    Ok(())
}
