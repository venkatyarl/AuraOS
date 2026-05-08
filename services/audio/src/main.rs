use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-audio] Starting...");

    let _audio_device = std::env::var("AURA_AUDIO_DEVICE").ok();

    let state = Arc::new(Mutex::new(AudioState::new()));

    // Probe devices on startup
    {
        let mut s = state.lock().unwrap();
        s.probe_devices();
        info!("Audio devices: {} inputs, {} outputs", s.inputs.len(), s.outputs.len());
    }

    // Subscribe to bus for audio commands
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Main loop — volume ducking, routing, device monitoring
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-audio] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(2));
        let mut s = state.lock().unwrap();
        s.monitor_devices();
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct AudioDevice {
    id: String,
    name: String,
    device_type: DeviceType,
    volume: f32,     // 0.0–1.0
    muted: bool,
    active: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
enum DeviceType { Input, Output }

struct AudioState {
    inputs: Vec<AudioDevice>,
    outputs: Vec<AudioDevice>,
    default_input: Option<String>,
    default_output: Option<String>,
    use_alsa: bool,
}

impl AudioState {
    fn new() -> Self {
        Self {
            inputs: vec![],
            outputs: vec![],
            default_input: None,
            default_output: None,
            use_alsa: std::process::Command::new("amixer").arg("--version").output().is_ok(),
        }
    }

    fn probe_devices(&mut self) {
        if self.use_alsa {
            self.probe_alsa();
        } else {
            self.add_mock_devices();
        }
    }

    fn probe_alsa(&mut self) {
        // Get playback (output) controls
        if let Ok(output) = std::process::Command::new("amixer")
            .args(["sget", "Master"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some((vol, muted)) = parse_amixer_master(&stdout) {
                self.outputs.push(AudioDevice {
                    id: "alsa-master".to_string(),
                    name: "Master".to_string(),
                    device_type: DeviceType::Output,
                    volume: vol,
                    muted,
                    active: true,
                });
                self.default_output = Some("alsa-master".to_string());
            }
        }

        // Get capture (input) controls
        if let Ok(output) = std::process::Command::new("amixer")
            .args(["sget", "Capture"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some((vol, muted)) = parse_amixer_master(&stdout) {
                self.inputs.push(AudioDevice {
                    id: "alsa-capture".to_string(),
                    name: "Capture".to_string(),
                    device_type: DeviceType::Input,
                    volume: vol,
                    muted,
                    active: true,
                });
                self.default_input = Some("alsa-capture".to_string());
            }
        }

        // Fallback to cards listing if no controls found
        if self.outputs.is_empty() {
            self.probe_alsa_cards();
        }
    }

    fn probe_alsa_cards(&mut self) {
        use std::fs;
        if let Ok(cards) = fs::read_to_string("/proc/asound/cards") {
            for line in cards.lines() {
                if line.trim().starts_with(|c: char| c.is_digit(10)) {
                    let parts: Vec<&str> = line.splitn(2, ':').collect();
                    if parts.len() >= 2 {
                        let id = parts[0].trim().to_string();
                        let name = parts[1].trim().to_string();
                        self.outputs.push(AudioDevice {
                            id: format!("hw:{}", id),
                            name: name.clone(),
                            device_type: DeviceType::Output,
                            volume: 0.8,
                            muted: false,
                            active: true,
                        });
                    }
                }
            }
        }

        if self.default_output.is_none() && !self.outputs.is_empty() {
            self.default_output = Some(self.outputs[0].id.clone());
        }
        if self.default_input.is_none() && !self.inputs.is_empty() {
            self.default_input = Some(self.inputs[0].id.clone());
        }
    }

    fn add_mock_devices(&mut self) {
        self.inputs.push(AudioDevice {
            id: "mock-mic".to_string(),
            name: "Mock Microphone".to_string(),
            device_type: DeviceType::Input,
            volume: 0.8,
            muted: false,
            active: true,
        });
        self.outputs.push(AudioDevice {
            id: "mock-speaker".to_string(),
            name: "Mock Speaker".to_string(),
            device_type: DeviceType::Output,
            volume: 0.8,
            muted: false,
            active: true,
        });
        self.default_input = Some("mock-mic".to_string());
        self.default_output = Some("mock-speaker".to_string());
    }

    fn monitor_devices(&mut self) {
        log::debug!("Monitoring audio devices");
        // Rescan ALSA state periodically
        if self.use_alsa {
            self.refresh_alsa_state();
        }
    }

    fn refresh_alsa_state(&mut self) {
        if let Ok(output) = std::process::Command::new("amixer")
            .args(["sget", "Master"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some((vol, muted)) = parse_amixer_master(&stdout) {
                for dev in &mut self.outputs {
                    if dev.id == "alsa-master" {
                        dev.volume = vol;
                        dev.muted = muted;
                    }
                }
            }
        }
    }

    fn set_volume(&mut self, device_id: &str, volume: f32) {
        let vol = volume.clamp(0.0, 1.0);

        // Update ALSA if available
        if self.use_alsa {
            let percent = (vol * 100.0) as u64;
            let control = if device_id == "alsa-master" {
                "Master"
            } else if device_id == "alsa-capture" {
                "Capture"
            } else {
                ""
            };
            if !control.is_empty() {
                let _ = std::process::Command::new("amixer")
                    .args(["sset", control, &format!("{}%", percent)])
                    .output();
            }
        }

        for dev in self.inputs.iter_mut().chain(self.outputs.iter_mut()) {
            if dev.id == device_id {
                dev.volume = vol;
                info!("Volume for {} set to {:.0}%", device_id, vol * 100.0);
                return;
            }
        }
        log::warn!("Device {} not found for set_volume", device_id);
    }

    fn set_mute(&mut self, device_id: &str, muted: bool) {
        if self.use_alsa {
            let control = if device_id == "alsa-master" {
                "Master"
            } else if device_id == "alsa-capture" {
                "Capture"
            } else {
                ""
            };
            if !control.is_empty() {
                let state = if muted { "mute" } else { "unmute" };
                let _ = std::process::Command::new("amixer")
                    .args(["sset", control, state])
                    .output();
            }
        }

        for dev in self.inputs.iter_mut().chain(self.outputs.iter_mut()) {
            if dev.id == device_id {
                dev.muted = muted;
                info!("Mute for {}: {}", device_id, muted);
                return;
            }
        }
        log::warn!("Device {} not found for set_mute", device_id);
    }

    fn get_status_json(&self) -> serde_json::Value {
        serde_json::json!({
            "inputs": self.inputs.iter().map(|d| serde_json::json!({
                "id": d.id, "name": d.name, "volume": d.volume,
                "muted": d.muted, "active": d.active,
                "default": self.default_input.as_ref() == Some(&d.id),
            })).collect::<Vec<_>>(),
            "outputs": self.outputs.iter().map(|d| serde_json::json!({
                "id": d.id, "name": d.name, "volume": d.volume,
                "muted": d.muted, "active": d.active,
                "default": self.default_output.as_ref() == Some(&d.id),
            })).collect::<Vec<_>>(),
        })
    }
}

/// Parse amixer sget Master output to extract (volume_0_1, muted)
fn parse_amixer_master(output: &str) -> Option<(f32, bool)> {
    // Look for: "Playback xxx%" or "Mono: Playback xxx [on]"
    for line in output.lines() {
        if line.contains("Playback") || line.contains("Mono") {
            // Extract percentage
            let vol = line.split("[").nth(1)
                .and_then(|s| s.split("%").next())
                .and_then(|s| s.parse::<f32>().ok())
                .map(|v| v / 100.0);

            // Extract mute state
            let muted = line.contains("[off]") || !line.contains("[on]");

            if let Some(v) = vol {
                return Some((v, muted));
            }
        }
    }
    None
}

fn subscribe_bus(state: Arc<Mutex<AudioState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to AuraOS bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["audio.*", "companion.listening"]});
            let _ = writeln!(&stream, "{}", sub);

            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) {
                            handle_bus_message(&msg, &state);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        Err(_) => {
            log::warn!("Bus not available, running standalone");
        }
    }
}

fn handle_bus_message(msg: &serde_json::Value, state: &Arc<Mutex<AudioState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("audio.set_volume") => {
            if let (Some(id), Some(vol)) = (
                data.get("device_id").and_then(|v| v.as_str()),
                data.get("volume").and_then(|v| v.as_f64()),
            ) {
                let mut s = state.lock().unwrap();
                s.set_volume(id, vol as f32);
            }
        }
        Some("audio.set_mute") => {
            if let (Some(id), Some(muted)) = (
                data.get("device_id").and_then(|v| v.as_str()),
                data.get("muted").and_then(|v| v.as_bool()),
            ) {
                let mut s = state.lock().unwrap();
                s.set_mute(id, muted);
            }
        }
        Some("audio.get_status") => {
            let s = state.lock().unwrap();
            let status = s.get_status_json();
            info!("Audio status: {}", status);
        }
        Some("companion.listening") => {
            info!("Companion listening — ducking output volume");
            let mut s = state.lock().unwrap();
            if let Some(ref default) = s.default_output.clone() {
                s.set_volume(default, 0.2);
            }
        }
        Some("companion.idle") => {
            info!("Companion idle — restoring output volume");
            let mut s = state.lock().unwrap();
            if let Some(ref default) = s.default_output.clone() {
                s.set_volume(default, 0.8);
            }
        }
        _ => {}
    }
}
