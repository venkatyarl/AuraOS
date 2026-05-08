use log::info;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    info!("AuraOS Bundle Manager — app packaging and sandboxing");

    let bundle_path = std::env::var("AURA_BUNDLE_PATH")
        .unwrap_or_else(|_| "/opt/auraos/apps".to_string());

    let state = Arc::new(Mutex::new(BundleManager::new(bundle_path)));

    // Scan installed bundles on startup
    {
        let mut s = state.lock().unwrap();
        s.scan_installed();
        info!("Installed bundles: {}", s.installed.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Keep alive
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-bundle-manager] SIGTERM received — shutting down gracefully");
            break;
        }

        thread::sleep(Duration::from_secs(60));
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Bundle {
    id: String,
    name: String,
    version: String,
    description: String,
    author: String,
    exec: String,
    exec_hash: Option<String>,
    icon: Option<String>,
    permissions: Vec<String>,
    sandboxed: bool,
    install_path: std::path::PathBuf,
}

struct BundleManager {
    installed: HashMap<String, Bundle>,
    apps_dir: std::path::PathBuf,
}

impl BundleManager {
    fn new(bundle_path: String) -> Self {
        let apps_dir = std::path::PathBuf::from(bundle_path);
        let _ = std::fs::create_dir_all(&apps_dir);
        Self { installed: HashMap::new(), apps_dir }
    }

    fn scan_installed(&mut self) {
        if let Ok(entries) = std::fs::read_dir(&self.apps_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let manifest_path = entry.path().join("manifest.toml");
                if manifest_path.exists() {
                    if let Ok(content) = std::fs::read_to_string(&manifest_path) {
                        if let Ok(manifest) = toml::from_str::<BundleManifest>(&content) {
                            let id = manifest.id.clone();
                            let exec_path = entry.path().join(&manifest.exec);
                            let exec_hash = compute_file_hash(&exec_path);
                            self.installed.insert(id.clone(), Bundle {
                                id,
                                name: manifest.name,
                                version: manifest.version,
                                description: manifest.description,
                                author: manifest.author,
                                exec: manifest.exec,
                                exec_hash,
                                icon: manifest.icon,
                                permissions: manifest.permissions,
                                sandboxed: manifest.sandboxed,
                                install_path: entry.path(),
                            });
                        }
                    }
                }
            }
        }

        // Mock bundles for testing
        if self.installed.is_empty() {
            self.add_mock_bundles();
        }
    }

    fn add_mock_bundles(&mut self) {
        self.installed.insert("com.auraos.files".to_string(), Bundle {
            id: "com.auraos.files".to_string(),
            name: "Files".to_string(),
            version: "0.1.0".to_string(),
            description: "File manager".to_string(),
            author: "AuraOS".to_string(),
            exec: "bin/aura-files".to_string(),
            exec_hash: None,
            icon: Some("📁".to_string()),
            permissions: vec!["fs.read_home".to_string(), "fs.write_home".to_string()],
            sandboxed: true,
            install_path: self.apps_dir.join("com.auraos.files"),
        });
        self.installed.insert("com.auraos.terminal".to_string(), Bundle {
            id: "com.auraos.terminal".to_string(),
            name: "Terminal".to_string(),
            version: "0.1.0".to_string(),
            description: "Terminal emulator".to_string(),
            author: "AuraOS".to_string(),
            exec: "bin/aura-terminal".to_string(),
            exec_hash: None,
            icon: Some("💻".to_string()),
            permissions: vec!["fs.read_home".to_string(), "process.spawn".to_string()],
            sandboxed: true,
            install_path: self.apps_dir.join("com.auraos.terminal"),
        });
    }

    fn install(&mut self, bundle_path: &std::path::Path) -> Result<String, String> {
        info!("Installing bundle from {:?}", bundle_path);

        // Verify manifest exists
        let manifest_path = bundle_path.join("manifest.toml");
        if !manifest_path.exists() {
            return Err("Missing manifest.toml".to_string());
        }

        let content = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Read manifest failed: {}", e))?;
        let manifest: BundleManifest = toml::from_str(&content)
            .map_err(|e| format!("Parse manifest failed: {}", e))?;

        let dest = self.apps_dir.join(&manifest.id);
        if dest.exists() {
            return Err(format!("Bundle {} already installed", manifest.id));
        }

        // Copy bundle directory
        std::fs::create_dir_all(&dest)
            .map_err(|e| format!("Create dir failed: {}", e))?;
        copy_dir_all(bundle_path, &dest)
            .map_err(|e| format!("Copy failed: {}", e))?;

        let exec_path = dest.join(&manifest.exec);
        let exec_hash = compute_file_hash(&exec_path);
        let id = manifest.id.clone();
        self.installed.insert(id.clone(), Bundle {
            id: id.clone(),
            name: manifest.name,
            version: manifest.version,
            description: manifest.description,
            author: manifest.author,
            exec: manifest.exec,
            exec_hash,
            icon: manifest.icon,
            permissions: manifest.permissions,
            sandboxed: manifest.sandboxed,
            install_path: dest,
        });

        info!("Installed bundle: {}", id);
        Ok(id)
    }

    fn uninstall(&mut self, id: &str) -> bool {
        if let Some(bundle) = self.installed.remove(id) {
            let _ = std::fs::remove_dir_all(&bundle.install_path);
            info!("Uninstalled bundle: {}", id);
            true
        } else {
            false
        }
    }

    fn launch(&self, id: &str) -> Option<std::process::Child> {
        self.installed.get(id).and_then(|bundle| {
            info!("Launching bundle: {} ({})", bundle.name, id);

            let exec_path = bundle.install_path.join(&bundle.exec);
            let canonical_install = bundle.install_path.canonicalize().ok()?;
            let canonical_exec = exec_path.canonicalize().ok()?;

            if !canonical_exec.starts_with(&canonical_install) {
                log::error!("Bundle exec path escapes install directory: {:?}", canonical_exec);
                return None;
            }

            if let Some(ref expected_hash) = bundle.exec_hash {
                let actual_hash = compute_file_hash(&canonical_exec)?;
                if &actual_hash != expected_hash {
                    log::error!("Bundle exec hash mismatch for {}: expected {}, got {}", bundle.id, expected_hash, actual_hash);
                    return None;
                }
            }

            std::process::Command::new(&canonical_exec)
                .current_dir(&bundle.install_path)
                .spawn()
                .ok()
        })
    }

    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "bundles": self.installed.values().map(|b| serde_json::json!({
                "id": b.id,
                "name": b.name,
                "version": b.version,
                "description": b.description,
                "author": b.author,
                "icon": b.icon,
                "sandboxed": b.sandboxed,
                "permissions": b.permissions,
            })).collect::<Vec<_>>(),
            "count": self.installed.len(),
        })
    }
}

#[derive(Debug, serde::Deserialize)]
struct BundleManifest {
    id: String,
    name: String,
    version: String,
    description: String,
    author: String,
    exec: String,
    icon: Option<String>,
    permissions: Vec<String>,
    #[serde(default)]
    sandboxed: bool,
}

fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> Result<(), std::io::Error> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let dest = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_all(&path, &dest)?;
        } else {
            std::fs::copy(&path, &dest)?;
        }
    }
    Ok(())
}

fn subscribe_bus(state: Arc<Mutex<BundleManager>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["bundle.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<BundleManager>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    match topic {
        Some("bundle.list") => {
            let s = state.lock().unwrap();
            let _ = publish_reply(msg, &s.to_json());
        }
        Some("bundle.install") => {
            if let Some(path) = data.get("path").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                let result = s.install(std::path::Path::new(path));
                let (id, error) = match result {
                    Ok(id) => (Some(id), None),
                    Err(e) => (None, Some(e)),
                };
                let _ = publish_reply(msg, &serde_json::json!({
                    "success": error.is_none(),
                    "id": id,
                    "error": error,
                }));
            }
        }
        Some("bundle.uninstall") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_str()) {
                let mut s = state.lock().unwrap();
                let success = s.uninstall(id);
                let _ = publish_reply(msg, &serde_json::json!({"success": success}));
            }
        }
        Some("bundle.launch") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_str()) {
                let s = state.lock().unwrap();
                let child = s.launch(id);
                let _ = publish_reply(msg, &serde_json::json!({
                    "success": child.is_some(),
                    "pid": child.map(|c| c.id()),
                }));
            }
        }
        _ => {}
    }
}

fn compute_file_hash(path: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 { break; }
        sha2::digest::Update::update(&mut hasher, &buf[..n]);
    }
    Some(format!("{:x}", hasher.finalize()))
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "bundle.reply", "data": data});
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
