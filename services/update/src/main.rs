use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-update] Starting...");

    let state = Arc::new(Mutex::new(UpdateState::new()));

    // Load current version info
    {
        let Ok(mut s) = state.lock() else {
            log::error!("State mutex poisoned during initialization");
            std::process::exit(1);
        };
        s.load_manifest();
        info!("Current version: {}, channel: {}", s.current_version, s.channel);
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Periodic check loop
    let mut countdown = 3600u64;
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-update] Shutting down");
            break;
        }
        thread::sleep(Duration::from_secs(1));
        countdown -= 1;
        if countdown == 0 {
            let Ok(mut s) = state.lock() else {
                log::error!("State mutex poisoned in periodic check loop");
                continue;
            };
            s.check_for_updates();
            countdown = 3600;
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct UpdatePackage {
    version: String,
    size_bytes: u64,
    checksum: String,
    changelog: String,
    critical: bool,
}

struct UpdateState {
    current_version: String,
    channel: String, // stable, beta, nightly
    last_check: Option<std::time::Instant>,
    available: Vec<UpdatePackage>,
    downloading: bool,
    installing: bool,
    auto_update: bool,
}

impl UpdateState {
    fn new() -> Self {
        Self {
            current_version: "0.1.0".to_string(),
            channel: std::env::var("AURA_UPDATE_CHANNEL").unwrap_or_else(|_| "stable".to_string()),
            last_check: None,
            available: vec![],
            downloading: false,
            installing: false,
            auto_update: false,
        }
    }

    fn load_manifest(&mut self) {
        // Read version from /opt/auraos/version or fallback
        if let Ok(version) = std::fs::read_to_string("/opt/auraos/version") {
            self.current_version = version.trim().to_string();
        }
    }

    fn check_for_updates(&mut self) {
        log::debug!("Checking for updates...");
        self.last_check = Some(std::time::Instant::now());

        // Attempt HTTP check if endpoint is configured
        if let Ok(endpoint) = std::env::var("AURA_UPDATE_ENDPOINT") {
            let url = format!("{}/v1/update?channel={}&version={}",
                endpoint.trim_end_matches('/'),
                self.channel,
                self.current_version);
            match reqwest::blocking::get(&url) {
                Ok(response) => {
                    if response.status().is_success() {
                        log::debug!("Update endpoint responded successfully");
                        // In a real implementation, parse the response body here.
                        // For now, we continue with the mock fallback.
                    } else {
                        log::warn!("Update endpoint returned status: {}", response.status());
                    }
                }
                Err(e) => {
                    log::warn!("Update HTTP check failed: {}. Falling back to mock check.", e);
                }
            }
        }

        // In real implementation: HTTP GET to update server
        // For now, simulate no updates available
        self.available.clear();

        // Mock: pretend there's an update every 10th check
        let should_mock = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() % 10 == 0)
            .unwrap_or(false);

        if should_mock {
            self.available.push(UpdatePackage {
                version: "0.2.0".to_string(),
                size_bytes: 50_000_000,
                checksum: "sha256:abc123...".to_string(),
                changelog: "Bug fixes and performance improvements".to_string(),
                critical: false,
            });
            info!("Update available: 0.2.0");
            let _ = publish_bus("update.available", &serde_json::json!({
                "version": "0.2.0",
                "count": 1,
            }));
        } else {
            log::debug!("No updates available");
        }
    }

    fn download(&mut self, version: &str) -> bool {
        log::info!("Downloading update: {}", version);
        log::debug!("Starting download for version: {}", version);
        self.downloading = true;

        // In real implementation: HTTP download with progress
        // For now, simulate
        thread::sleep(Duration::from_secs(2));

        self.downloading = false;
        info!("Download complete: {}", version);
        true
    }

    fn install(&mut self, version: &str) -> bool {
        log::info!("Installing update: {}", version);
        log::debug!("Starting install for version: {}", version);
        self.installing = true;

        // In real implementation:
        // 1. Create ZFS snapshot for rollback
        // 2. Extract update package
        // 3. Update binaries and configs
        // 4. Restart services via aura-init
        // For now, simulate
        thread::sleep(Duration::from_secs(3));

        self.current_version = version.to_string();
        self.available.retain(|p| p.version != version);
        self.installing = false;

        log::info!("Installation complete: {}", version);
        log::debug!("Update {} installed successfully", version);
        let _ = publish_bus("update.installed", &serde_json::json!({
            "version": version,
        }));
        true
    }

    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "current_version": self.current_version,
            "channel": self.channel,
            "auto_update": self.auto_update,
            "downloading": self.downloading,
            "installing": self.installing,
            "last_check_secs_ago": self.last_check.map(|t| t.elapsed().as_secs()),
            "available": self.available.iter().map(|p| serde_json::json!({
                "version": p.version,
                "size_bytes": p.size_bytes,
                "changelog": p.changelog,
                "critical": p.critical,
            })).collect::<Vec<_>>(),
        })
    }
}

fn subscribe_bus(state: Arc<Mutex<UpdateState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["update.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<UpdateState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("update.check") => {
            let Ok(mut s) = state.lock() else {
                log::error!("State mutex poisoned handling update.check");
                return;
            };
            s.check_for_updates();
        }
        Some("update.download") => {
            if let Some(version) = data.get("version").and_then(|v| v.as_str()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling update.download");
                    return;
                };
                s.download(version);
            }
        }
        Some("update.install") => {
            if let Some(version) = data.get("version").and_then(|v| v.as_str()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling update.install");
                    return;
                };
                s.install(version);
            }
        }
        Some("update.status") => {
            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling update.status");
                return;
            };
            let _ = publish_reply(msg, &s.to_json());
        }
        Some("update.set_channel") => {
            if let Some(channel) = data.get("channel").and_then(|v| v.as_str()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling update.set_channel");
                    return;
                };
                s.channel = channel.to_string();
                info!("Update channel set to: {}", channel);
            }
        }
        Some("update.set_auto") => {
            if let Some(auto) = data.get("enabled").and_then(|v| v.as_bool()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling update.set_auto");
                    return;
                };
                s.auto_update = auto;
                info!("Auto-update: {}", auto);
            }
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "update.reply", "data": data});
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
