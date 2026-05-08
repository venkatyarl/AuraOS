//! AuraOS Network Driver daemon
//!
//! Manages network interfaces, monitors connectivity, publishes state to the bus.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Network Driver starting...");

    let interface = std::env::var("AURA_NET_INTERFACE").unwrap_or_else(|_| "wlan0".to_string());
    let dhcp_timeout: u64 = std::env::var("AURA_NET_DHCP_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);

    let mut bus = OptionalBusClient::connect("aura-network-driver");
    bus.subscribe("network.up");
    bus.subscribe("network.down");
    bus.subscribe("network.dhcp_request");
    bus.subscribe("network.scan_wifi");

    println!("  Interface: {} (DHCP timeout: {}s)", interface, dhcp_timeout);

    let mut last_interfaces: Vec<InterfaceInfo> = Vec::new();
    let mut last_wifi_scan = Instant::now() - Duration::from_secs(31);

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[network-driver] SIGTERM received — shutting down gracefully");
            break;
        }

        // Scan network interfaces
        let interfaces = scan_interfaces();
        if interfaces != last_interfaces {
            bus.publish(
                "network.interface_changed",
                serde_json::json!({ "interfaces": interfaces }),
            );
            last_interfaces = interfaces;
        }

        // Read stats for the configured interface
        if let Ok(stats) = read_interface_stats(&interface) {
            log::debug!("[network-driver] {} stats: {:?}", interface, stats);
        }

        // Mock WiFi scan every 30s
        if last_wifi_scan.elapsed() >= Duration::from_secs(30) {
            let ssids = mock_wifi_scan();
            bus.publish(
                "network.wifi_scan_result",
                serde_json::json!({ "interface": interface, "networks": ssids }),
            );
            last_wifi_scan = Instant::now();
        }

        // Handle bus messages
        for msg in bus.drain() {
            if msg.op != BusOp::Event && msg.op != BusOp::Req {
                continue;
            }
            match msg.topic.as_deref() {
                Some("network.up") => {
                    log::info!("[network-driver] Bringing {} up", interface);
                    bus.publish(
                        "network.interface_changed",
                        serde_json::json!({ "interface": interface, "state": "up" }),
                    );
                }
                Some("network.down") => {
                    log::info!("[network-driver] Bringing {} down", interface);
                    bus.publish(
                        "network.interface_changed",
                        serde_json::json!({ "interface": interface, "state": "down" }),
                    );
                }
                Some("network.dhcp_request") => {
                    log::info!("[network-driver] DHCP request on {}", interface);
                    bus.publish(
                        "network.dhcp_leased",
                        serde_json::json!({
                            "interface": interface,
                            "ip": "192.168.1.100",
                            "subnet": "255.255.255.0",
                            "gateway": "192.168.1.1",
                            "lease_time": dhcp_timeout,
                        }),
                    );
                }
                Some("network.scan_wifi") => {
                    log::info!("[network-driver] WiFi scan requested on {}", interface);
                    let ssids = mock_wifi_scan();
                    bus.publish(
                        "network.wifi_scan_result",
                        serde_json::json!({ "interface": interface, "networks": ssids }),
                    );
                    last_wifi_scan = Instant::now();
                }
                _ => {}
            }
        }

        thread::sleep(Duration::from_millis(500));
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct InterfaceInfo {
    name: String,
    mac: Option<String>,
    operstate: Option<String>,
}

fn scan_interfaces() -> Vec<InterfaceInfo> {
    let mut interfaces = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "lo" {
                continue;
            }
            let mac = std::fs::read_to_string(format!("/sys/class/net/{}/address", name))
                .ok()
                .map(|s| s.trim().to_string());
            let operstate = std::fs::read_to_string(format!("/sys/class/net/{}/operstate", name))
                .ok()
                .map(|s| s.trim().to_string());
            interfaces.push(InterfaceInfo { name, mac, operstate });
        }
    }
    interfaces
}

#[derive(Debug, Clone, serde::Serialize)]
struct InterfaceStats {
    rx_bytes: u64,
    tx_bytes: u64,
    rx_packets: u64,
    tx_packets: u64,
}

fn read_interface_stats(iface: &str) -> std::io::Result<InterfaceStats> {
    let base = format!("/sys/class/net/{}/statistics", iface);
    let read_u64 = |name: &str| -> std::io::Result<u64> {
        let content = std::fs::read_to_string(format!("{}/{}", base, name))?;
        content.trim().parse::<u64>().map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, e)
        })
    };
    Ok(InterfaceStats {
        rx_bytes: read_u64("rx_bytes").unwrap_or(0),
        tx_bytes: read_u64("tx_bytes").unwrap_or(0),
        rx_packets: read_u64("rx_packets").unwrap_or(0),
        tx_packets: read_u64("tx_packets").unwrap_or(0),
    })
}

fn mock_wifi_scan() -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"ssid": "AuraOS-Test", "signal": -45, "security": "WPA3"}),
        serde_json::json!({"ssid": "HomeNetwork", "signal": -62, "security": "WPA2"}),
        serde_json::json!({"ssid": "GuestWiFi", "signal": -78, "security": "Open"}),
    ]
}
