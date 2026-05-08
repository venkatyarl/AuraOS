use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-network-config] Starting...");

    let state = Arc::new(Mutex::new(NetworkState::new()));

    // Probe network interfaces
    {
        let Ok(mut s) = state.lock() else {
            log::error!("State mutex poisoned during initialization");
            std::process::exit(1);
        };
        s.probe_interfaces();
        info!("Network: {} interfaces, WiFi: {}", s.interfaces.len(), s.wifi_networks.len());
    }

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Periodic WiFi scan
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-network-config] Shutting down");
            break;
        }
        thread::sleep(Duration::from_secs(30));
        let Ok(mut s) = state.lock() else {
            log::error!("State mutex poisoned in periodic WiFi scan");
            continue;
        };
        s.scan_wifi();
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct NetworkInterface {
    name: String,
    interface_type: InterfaceType,
    mac: String,
    ip: Option<String>,
    gateway: Option<String>,
    connected: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum InterfaceType { Ethernet, Wifi, Loopback, Other }

#[derive(Debug, Clone)]
struct WifiNetwork {
    ssid: String,
    #[allow(dead_code)]
    bssid: String,
    signal: i32,     // dBm
    secured: bool,
    connected: bool,
    saved: bool,
}

struct NetworkState {
    interfaces: Vec<NetworkInterface>,
    wifi_networks: Vec<WifiNetwork>,
    dns_servers: Vec<String>,
    vpn_connected: bool,
}

impl NetworkState {
    fn new() -> Self {
        let dns_servers = Self::resolve_dns_servers();
        Self {
            interfaces: vec![],
            wifi_networks: vec![],
            dns_servers,
            vpn_connected: false,
        }
    }

    fn resolve_dns_servers() -> Vec<String> {
        // Try /etc/resolv.conf first
        if let Ok(content) = std::fs::read_to_string("/etc/resolv.conf") {
            let servers: Vec<String> = content
                .lines()
                .filter_map(|line| {
                    let trimmed = line.trim();
                    if trimmed.starts_with("nameserver ") {
                        trimmed.split_whitespace().nth(1).map(|s| s.to_string())
                    } else {
                        None
                    }
                })
                .collect();
            if !servers.is_empty() {
                return servers;
            }
        }

        // Fall back to env var
        if let Ok(env_dns) = std::env::var("AURA_DNS_SERVERS") {
            let servers: Vec<String> = env_dns
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !servers.is_empty() {
                return servers;
            }
        }

        // Default fallback
        vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()]
    }

    fn probe_interfaces(&mut self) {
        log::debug!("Probing network interfaces");
        // Read /sys/class/net for interfaces
        match std::fs::read_dir("/sys/class/net") {
            Ok(entries) => {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name == "lo" {
                        self.interfaces.push(NetworkInterface {
                            name: name.clone(),
                            interface_type: InterfaceType::Loopback,
                            mac: "00:00:00:00:00:00".to_string(),
                            ip: Some("127.0.0.1".to_string()),
                            gateway: None,
                            connected: true,
                        });
                        continue;
                    }

                    let mac_path = entry.path().join("address");
                    let mac = std::fs::read_to_string(&mac_path).unwrap_or_default().trim().to_string();

                    let iface_type = if std::path::Path::new(&format!("/sys/class/net/{}/wireless", name)).exists() {
                        InterfaceType::Wifi
                    } else {
                        InterfaceType::Ethernet
                    };

                    let operstate_path = entry.path().join("operstate");
                    let connected = std::fs::read_to_string(&operstate_path)
                        .map(|s| s.trim() == "up" || s.trim() == "unknown")
                        .unwrap_or(false);

                    self.interfaces.push(NetworkInterface {
                        name,
                        interface_type: iface_type,
                        mac,
                        ip: None,
                        gateway: None,
                        connected,
                    });
                }
            }
            Err(e) => {
                log::warn!("Failed to enumerate network interfaces: {}", e);
            }
        }

        if self.interfaces.len() <= 1 {
            // Mock interfaces for Docker
            self.interfaces.push(NetworkInterface {
                name: "eth0".to_string(),
                interface_type: InterfaceType::Ethernet,
                mac: "02:42:ac:11:00:02".to_string(),
                ip: Some("172.17.0.2".to_string()),
                gateway: Some("172.17.0.1".to_string()),
                connected: true,
            });
            self.interfaces.push(NetworkInterface {
                name: "wlan0".to_string(),
                interface_type: InterfaceType::Wifi,
                mac: "aa:bb:cc:dd:ee:ff".to_string(),
                ip: None,
                gateway: None,
                connected: false,
            });
        }
    }

    fn scan_wifi(&mut self) {
        // In real implementation: use iw/iwlist or wpa_supplicant
        // For now, use configurable mock data
        if self.wifi_networks.is_empty() {
            if let Ok(mock_json) = std::env::var("AURA_WIFI_SCAN_MOCK") {
                if let Ok(mock_networks) = serde_json::from_str::<Vec<serde_json::Value>>(&mock_json) {
                    self.wifi_networks = mock_networks.into_iter().filter_map(|v| {
                        Some(WifiNetwork {
                            ssid: v.get("ssid")?.as_str()?.to_string(),
                            bssid: v.get("bssid")?.as_str()?.to_string(),
                            signal: v.get("signal")?.as_i64()? as i32,
                            secured: v.get("secured")?.as_bool()?,
                            connected: v.get("connected")?.as_bool()?,
                            saved: v.get("saved")?.as_bool()?,
                        })
                    }).collect();
                    if !self.wifi_networks.is_empty() {
                        return;
                    }
                }
            }

            self.wifi_networks = vec![
                WifiNetwork {
                    ssid: "AuraOS-Home".to_string(),
                    bssid: "AA:BB:CC:11:22:33".to_string(),
                    signal: -45,
                    secured: true,
                    connected: true,
                    saved: true,
                },
                WifiNetwork {
                    ssid: "Guest-Network".to_string(),
                    bssid: "AA:BB:CC:44:55:66".to_string(),
                    signal: -62,
                    secured: true,
                    connected: false,
                    saved: false,
                },
            ];
        }
    }

    fn connect_wifi(&mut self, ssid: &str, password: Option<&str>) -> bool {
        log::debug!("Connecting to WiFi: {}", ssid);
        for net in &mut self.wifi_networks {
            if net.ssid == ssid {
                net.connected = true;
                net.saved = true;
                info!("Connected to WiFi: {} (password: {})", ssid, password.is_some());
                return true;
            }
        }
        log::warn!("WiFi network {} not found", ssid);
        false
    }

    fn disconnect_wifi(&mut self, ssid: &str) -> bool {
        log::debug!("Disconnecting from WiFi: {}", ssid);
        for net in &mut self.wifi_networks {
            if net.ssid == ssid {
                net.connected = false;
                info!("Disconnected from WiFi: {}", ssid);
                return true;
            }
        }
        log::warn!("WiFi network {} not found for disconnect", ssid);
        false
    }

    fn set_dns(&mut self, servers: Vec<String>) {
        log::debug!("Setting DNS servers to: {:?}", servers);
        self.dns_servers = servers.clone();
        info!("DNS servers set to: {:?}", servers);
        // In real implementation: write to /etc/resolv.conf
    }

    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "interfaces": self.interfaces.iter().map(|i| serde_json::json!({
                "name": i.name,
                "type": format!("{:?}", i.interface_type).to_lowercase(),
                "mac": i.mac,
                "ip": i.ip,
                "gateway": i.gateway,
                "connected": i.connected,
            })).collect::<Vec<_>>(),
            "wifi": self.wifi_networks.iter().map(|w| serde_json::json!({
                "ssid": w.ssid,
                "signal": w.signal,
                "secured": w.secured,
                "connected": w.connected,
                "saved": w.saved,
            })).collect::<Vec<_>>(),
            "dns": self.dns_servers,
            "vpn": self.vpn_connected,
        })
    }
}

fn subscribe_bus(state: Arc<Mutex<NetworkState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["network.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<NetworkState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("network.wifi.scan") => {
            let Ok(mut s) = state.lock() else {
                log::error!("State mutex poisoned handling network.wifi.scan");
                return;
            };
            s.scan_wifi();
        }
        Some("network.wifi.connect") => {
            if let Some(ssid) = data.get("ssid").and_then(|v| v.as_str()) {
                let password = data.get("password").and_then(|v| v.as_str());
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling network.wifi.connect");
                    return;
                };
                s.connect_wifi(ssid, password);
            }
        }
        Some("network.wifi.disconnect") => {
            if let Some(ssid) = data.get("ssid").and_then(|v| v.as_str()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling network.wifi.disconnect");
                    return;
                };
                s.disconnect_wifi(ssid);
            }
        }
        Some("network.set_dns") => {
            if let Some(servers) = data.get("servers").and_then(|v| v.as_array()) {
                let servers: Vec<String> = servers.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling network.set_dns");
                    return;
                };
                s.set_dns(servers);
            }
        }
        Some("network.status") => {
            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling network.status");
                return;
            };
            let _ = publish_reply(msg, &s.to_json());
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "network.reply", "data": data});
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
