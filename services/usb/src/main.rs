use log::info;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-usb] Starting...");

    let mount_path = std::env::var("AURA_USB_MOUNT_PATH")
        .unwrap_or_else(|_| "/media/aura".to_string());

    let state = Arc::new(Mutex::new(UsbState::new(mount_path.clone())));

    // Ensure mount point exists
    let _ = std::fs::create_dir_all(&mount_path);

    // Initial scan
    {
        let mut s = state.lock().unwrap();
        s.scan_devices();
        info!("USB: {} devices mounted", s.mounted.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Polling loop for hotplug
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-usb] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(3));
        let mut s = state.lock().unwrap();
        s.detect_changes();
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct UsbDevice {
    id: String,
    label: String,
    vendor: String,
    model: String,
    size_bytes: u64,
    filesystem: String,
    device_path: String,
    mount_point: Option<String>,
    mounted: bool,
}

struct UsbState {
    known_devices: HashMap<String, UsbDevice>,
    mounted: Vec<String>,
    mock_mode: bool,
    mount_base: String,
}

impl UsbState {
    fn new(mount_base: String) -> Self {
        Self { known_devices: HashMap::new(), mounted: vec![], mock_mode: false, mount_base }
    }

    fn scan_devices(&mut self) {
        // Check for real USB block devices
        let usb_dir = std::path::Path::new("/dev/disk/by-id");
        if usb_dir.exists() {
            if let Ok(entries) = std::fs::read_dir(usb_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("usb-") && !name.ends_with("-part1") && !name.contains("-part") {
                        let id = name.clone();
                        let path = entry.path().canonicalize().unwrap_or(entry.path());
                        
                        self.known_devices.insert(id.clone(), UsbDevice {
                            id: id.clone(),
                            label: name.replace("usb-", "").replace("_", " "),
                            vendor: "Unknown".to_string(),
                            model: "USB Storage".to_string(),
                            size_bytes: 0,
                            filesystem: "auto".to_string(),
                            device_path: path.to_string_lossy().to_string(),
                            mount_point: None,
                            mounted: false,
                        });
                    }
                }
            }
        }

        if self.known_devices.is_empty() {
            self.mock_mode = true;
            self.add_mock_device();
        }
    }

    fn add_mock_device(&mut self) {
        self.known_devices.insert("mock-usb-001".to_string(), UsbDevice {
            id: "mock-usb-001".to_string(),
            label: "Mock USB Drive".to_string(),
            vendor: "AuraOS".to_string(),
            model: "Mock Storage".to_string(),
            size_bytes: 16_000_000_000,
            filesystem: "exfat".to_string(),
            device_path: "/dev/mockusb0".to_string(),
            mount_point: None,
            mounted: false,
        });
    }

    fn detect_changes(&mut self) {
        if self.mock_mode {
            return; // No hotplug in mock mode
        }
        log::debug!("Detecting USB changes");

        // Rescan and detect new/removed devices
        let previous: HashMap<String, UsbDevice> = self.known_devices.clone();
        self.known_devices.clear();
        self.scan_devices();

        // Detect removals
        for (id, dev) in &previous {
            if !self.known_devices.contains_key(id) && dev.mounted {
                info!("USB device removed: {} — unmounting", id);
                self.unmount(id);
            }
        }

        // Detect insertions
        let to_mount: Vec<String> = self.known_devices.iter()
            .filter(|(id, dev)| !previous.contains_key(*id) && !dev.mounted)
            .map(|(id, _)| id.clone())
            .collect();
        for id in to_mount {
            info!("USB device inserted: {} — auto-mounting", id);
            self.mount(&id);
        }
    }

    fn mount(&mut self, id: &str) -> bool {
        if let Some(dev) = self.known_devices.get_mut(id) {
            let mount_point = format!("{}/{}", self.mount_base, sanitize_label(&dev.label));
            let _ = std::fs::create_dir_all(&mount_point);

            if !self.mock_mode {
                // Real mount via mount command
                let fs_type = match dev.filesystem.as_str() {
                    "auto" => "-o auto",
                    other => &format!("-t {}", other),
                };
                let output = std::process::Command::new("mount")
                    .args(&[fs_type, &dev.device_path, &mount_point])
                    .output();
                if let Ok(out) = output {
                    if !out.status.success() {
                        info!("Mount failed: {}", String::from_utf8_lossy(&out.stderr));
                        return false;
                    }
                }
            }

            dev.mount_point = Some(mount_point.clone());
            dev.mounted = true;
            self.mounted.push(id.to_string());
            info!("Mounted {} at {}", id, mount_point);
            return true;
        }
        false
    }

    fn unmount(&mut self, id: &str) -> bool {
        if let Some(dev) = self.known_devices.get_mut(id) {
            if let Some(ref mp) = dev.mount_point {
                if !self.mock_mode {
                    let _ = std::process::Command::new("umount")
                        .arg(mp)
                        .output();
                }
                dev.mounted = false;
                dev.mount_point = None;
                self.mounted.retain(|m| m != id);
                info!("Unmounted {}", id);
                return true;
            }
        }
        false
    }

    fn eject(&mut self, id: &str) -> bool {
        self.unmount(id);
        if let Some(dev) = self.known_devices.get(id) {
            if !self.mock_mode {
                let _ = std::process::Command::new("eject")
                    .arg(&dev.device_path)
                    .output();
            }
        }
        self.known_devices.remove(id);
        info!("Ejected {}", id);
        true
    }

    fn get_devices_json(&self) -> serde_json::Value {
        serde_json::json!({
            "mock_mode": self.mock_mode,
            "devices": self.known_devices.values().map(|d| serde_json::json!({
                "id": d.id,
                "label": d.label,
                "vendor": d.vendor,
                "model": d.model,
                "size_bytes": d.size_bytes,
                "filesystem": d.filesystem,
                "mounted": d.mounted,
                "mount_point": d.mount_point,
            })).collect::<Vec<_>>(),
        })
    }
}

fn sanitize_label(label: &str) -> String {
    label.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

fn subscribe_bus(state: Arc<Mutex<UsbState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["usb.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<UsbState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("usb.mount") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.mount(id);
            }
        }
        Some("usb.unmount") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.unmount(id);
            }
        }
        Some("usb.eject") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.eject(id);
            }
        }
        Some("usb.devices") => {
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
            "topic": "usb.reply",
            "data": data,
        });
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
