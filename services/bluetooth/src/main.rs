use log::info;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-bluetooth] Starting...");

    let _bt_adapter = std::env::var("AURA_BT_ADAPTER")
        .unwrap_or_else(|_| "0".to_string());

    let state = Arc::new(Mutex::new(BluetoothState::new()));

    // Probe adapter on startup
    {
        let mut s = state.lock().unwrap();
        s.probe_adapter();
        info!("Bluetooth: {} devices known", s.devices.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Periodic scan
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-bluetooth] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(30));
        let mut s = state.lock().unwrap();
        s.scan_devices();
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct BluetoothDevice {
    mac: String,
    name: String,
    device_class: DeviceClass,
    paired: bool,
    connected: bool,
    trusted: bool,
    rssi: Option<i16>,
    battery: Option<u8>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum DeviceClass {
    Audio,      // Headphones, speakers
    Input,      // Keyboard, mouse
    Phone,      // Mobile phone
    Computer,   // Laptop, desktop
    Other,
}

struct BluetoothState {
    adapter_present: bool,
    adapter_powered: bool,
    devices: HashMap<String, BluetoothDevice>,
    scanning: bool,
}

impl BluetoothState {
    fn new() -> Self {
        Self {
            adapter_present: false,
            adapter_powered: false,
            devices: HashMap::new(),
            scanning: false,
        }
    }

    fn probe_adapter(&mut self) {
        // Check for Bluetooth adapter via /sys/class/bluetooth
        if std::path::Path::new("/sys/class/bluetooth").exists() {
            if let Ok(entries) = std::fs::read_dir("/sys/class/bluetooth") {
                self.adapter_present = entries.filter_map(|e| e.ok()).count() > 0;
            }
        }
        if self.adapter_present {
            info!("Bluetooth adapter detected");
            self.adapter_powered = true;
            self.scan_devices();
        } else {
            info!("No Bluetooth adapter — running in mock mode");
            self.add_mock_device();
        }
    }

    fn add_mock_device(&mut self) {
        self.devices.insert("AA:BB:CC:DD:EE:01".to_string(), BluetoothDevice {
            mac: "AA:BB:CC:DD:EE:01".to_string(),
            name: "Mock Headphones".to_string(),
            device_class: DeviceClass::Audio,
            paired: true,
            connected: false,
            trusted: true,
            rssi: Some(-55),
            battery: Some(80),
        });
    }

    fn scan_devices(&mut self) {
        if !self.adapter_present {
            return;
        }
        log::debug!("Scanning for Bluetooth devices");
        // In a real implementation:
        // 1. Use D-Bus to talk to bluez, OR
        // 2. Directly use raw HCI sockets (eventually replacing bluez entirely)
        // For now, just log that we would scan
        info!("Bluetooth scan would run here");
    }

    fn connect(&mut self, mac: &str) -> bool {
        if let Some(dev) = self.devices.get_mut(mac) {
            if dev.paired {
                dev.connected = true;
                info!("Connected to {} ({})", dev.name, mac);
                return true;
            } else {
                log::warn!("Connect failed: {} ({}) not paired", dev.name, mac);
            }
        } else {
            log::warn!("Connect failed: device {} not found", mac);
        }
        false
    }

    fn disconnect(&mut self, mac: &str) -> bool {
        if let Some(dev) = self.devices.get_mut(mac) {
            dev.connected = false;
            info!("Disconnected from {} ({})", dev.name, mac);
            return true;
        }
        log::warn!("Disconnect failed: device {} not found", mac);
        false
    }

    fn pair(&mut self, mac: &str) -> bool {
        if let Some(dev) = self.devices.get_mut(mac) {
            dev.paired = true;
            dev.trusted = true;
            info!("Paired with {} ({})", dev.name, mac);
            return true;
        }
        log::warn!("Pair failed: device {} not found", mac);
        false
    }

    fn remove(&mut self, mac: &str) -> bool {
        if self.devices.remove(mac).is_some() {
            info!("Removed device {}", mac);
            return true;
        }
        log::warn!("Remove failed: device {} not found", mac);
        false
    }

    fn get_devices_json(&self) -> serde_json::Value {
        serde_json::json!({
            "adapter_present": self.adapter_present,
            "adapter_powered": self.adapter_powered,
            "scanning": self.scanning,
            "devices": self.devices.values().map(|d| serde_json::json!({
                "mac": d.mac,
                "name": d.name,
                "class": format!("{:?}", d.device_class).to_lowercase(),
                "paired": d.paired,
                "connected": d.connected,
                "trusted": d.trusted,
                "rssi": d.rssi,
                "battery": d.battery,
            })).collect::<Vec<_>>(),
        })
    }
}

fn subscribe_bus(state: Arc<Mutex<BluetoothState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["bluetooth.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<BluetoothState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("bluetooth.scan") => {
            let mut s = state.lock().unwrap();
            s.scanning = true;
            s.scan_devices();
        }
        Some("bluetooth.connect") => {
            if let Some(mac) = data.get("mac").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.connect(mac);
            }
        }
        Some("bluetooth.disconnect") => {
            if let Some(mac) = data.get("mac").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.disconnect(mac);
            }
        }
        Some("bluetooth.pair") => {
            if let Some(mac) = data.get("mac").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.pair(mac);
            }
        }
        Some("bluetooth.remove") => {
            if let Some(mac) = data.get("mac").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.remove(mac);
            }
        }
        Some("bluetooth.devices") => {
            let s = state.lock().unwrap();
            let json = s.get_devices_json();
            let _ = publish_reply(msg, &json);
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({
            "topic": "bluetooth.reply",
            "data": data,
        });
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
