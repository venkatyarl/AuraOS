use log::info;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    info!("AuraOS Settings Store — replacing gsettings/dconf");

    let settings_path = std::env::var("AURA_SETTINGS_PATH").ok();

    let state = Arc::new(Mutex::new(SettingsStore::new(settings_path)));

    // Load existing settings
    {
        let mut s = state.lock().unwrap();
        s.load();
        info!("Loaded {} settings keys", s.data.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Auto-save loop
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-settings-store] SIGTERM received — shutting down gracefully");
            break;
        }

        thread::sleep(Duration::from_secs(30));
        let mut s = state.lock().unwrap();
        if s.dirty {
            if let Err(e) = s.save() {
                log::warn!("Failed to save settings: {}", e);
            }
        }
    }
}

struct SettingsStore {
    data: HashMap<String, serde_json::Value>,
    path: std::path::PathBuf,
    dirty: bool,
}

impl SettingsStore {
    fn new(settings_path: Option<String>) -> Self {
        let path = if let Some(p) = settings_path {
            std::path::PathBuf::from(p)
        } else {
            let config_dir = dirs::config_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
                .join("auraos");
            let _ = std::fs::create_dir_all(&config_dir);
            config_dir.join("settings.json")
        };

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        Self {
            data: HashMap::new(),
            path,
            dirty: false,
        }
    }

    fn load(&mut self) {
        if self.path.exists() {
            if let Ok(content) = std::fs::read_to_string(&self.path) {
                if let Ok(parsed) = serde_json::from_str::<HashMap<String, serde_json::Value>>(&content) {
                    self.data = parsed;
                }
            }
        }

        // Ensure default settings exist
        self.ensure_defaults();
    }

    fn save(&mut self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.data)
            .map_err(|e| format!("JSON serialize failed: {}", e))?;

        // Atomic write: write to temp file, then rename
        let tmp_path = self.path.with_extension("tmp");
        std::fs::write(&tmp_path, &json)
            .map_err(|e| format!("Write temp file failed: {}", e))?;

        // Ensure data is on disk
        if let Ok(file) = std::fs::File::open(&tmp_path) {
            let _ = file.sync_all();
        }

        // Atomic rename
        std::fs::rename(&tmp_path, &self.path)
            .map_err(|e| format!("Rename failed: {}", e))?;

        self.dirty = false;
        info!("Settings saved atomically to {:?}", self.path);
        Ok(())
    }

    fn ensure_defaults(&mut self) {
        let defaults = vec![
            ("aura.shell.theme".to_string(), serde_json::json!("dark")),
            ("aura.shell.accent_color".to_string(), serde_json::json!("#7B61FF")),
            ("aura.display.brightness".to_string(), serde_json::json!(0.8)),
            ("aura.display.night_light".to_string(), serde_json::json!(false)),
            ("aura.display.auto_brightness".to_string(), serde_json::json!(false)),
            ("aura.audio.output_volume".to_string(), serde_json::json!(0.8)),
            ("aura.audio.input_volume".to_string(), serde_json::json!(0.8)),
            ("aura.audio.mute".to_string(), serde_json::json!(false)),
            ("aura.notifications.do_not_disturb".to_string(), serde_json::json!(false)),
            ("aura.network.dns".to_string(), serde_json::json!(["1.1.1.1", "8.8.8.8"])),
            ("aura.power.auto_suspend".to_string(), serde_json::json!(300)), // seconds
            ("aura.power.show_battery".to_string(), serde_json::json!(true)),
            ("aura.accessibility.large_text".to_string(), serde_json::json!(false)),
            ("aura.accessibility.reduce_motion".to_string(), serde_json::json!(false)),
        ];

        for (key, value) in defaults {
            self.data.entry(key).or_insert(value);
        }
        self.dirty = true;
    }

    fn get(&self, key: &str) -> Option<serde_json::Value> {
        self.data.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: serde_json::Value) {
        info!("Setting {} = {}", key, value);
        self.data.insert(key.to_string(), value);
        self.dirty = true;

        // Publish change event
        let _ = publish_bus("settings.changed", &serde_json::json!({"key": key}));
    }

    fn reset(&mut self, key: &str) {
        info!("Resetting {}", key);
        self.data.remove(key);
        self.dirty = true;
    }

    fn list(&self, prefix: Option<&str>) -> HashMap<String, serde_json::Value> {
        match prefix {
            Some(p) => self.data.iter()
                .filter(|(k, _)| k.starts_with(p))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            None => self.data.clone(),
        }
    }
}

fn subscribe_bus(state: Arc<Mutex<SettingsStore>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["settings.*"]});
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
        Err(_) => info!("Bus not available, running standalone"),
    }
}

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<SettingsStore>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    match topic {
        Some("settings.get") => {
            if let Some(key) = data.get("key").and_then(|v| v.as_str()) {
                let s = state.lock().unwrap();
                let value = s.get(key);
                let _ = publish_reply(msg, &serde_json::json!({"key": key, "value": value}));
            }
        }
        Some("settings.set") => {
            if let Some(key) = data.get("key").and_then(|v| v.as_str()) {
                if let Some(value) = data.get("value") {
                    let mut s = state.lock().unwrap();
                    s.set(key, value.clone());
                }
            }
        }
        Some("settings.reset") => {
            if let Some(key) = data.get("key").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                s.reset(key);
            }
        }
        Some("settings.list") => {
            let prefix = data.get("prefix").and_then(|v| v.as_str());
            let s = state.lock().unwrap();
            let items = s.list(prefix);
            let _ = publish_reply(msg, &serde_json::json!({"settings": items}));
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "settings.reply", "data": data});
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

// Simple dirs::config_dir replacement for minimal dependencies
mod dirs {
    pub fn config_dir() -> Option<std::path::PathBuf> {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| {
                    let mut path = std::path::PathBuf::from(home);
                    path.push(".config");
                    path
                })
            })
    }
}
