//! AuraOS Network Service daemon
//!
//! Replaces NetworkManager on AuraOS. Manages network interfaces,
//! monitors connectivity, publishes state to the bus.

use aura_network_service::{
    interface::NetworkInterface,
    status::{NetworkStatus, ConnectivityLevel},
    dns::DnsResolver,
};
use aura_bus::client::OptionalBusClient;
use std::time::Duration;

fn main() {
    env_logger::init();
    println!("AuraOS Network Service starting...");

    // Bus integration
    let mut bus = OptionalBusClient::connect("aura-network");
    bus.publish("network.starting", serde_json::json!({}));

    // Initial interface scan
    let interfaces = NetworkInterface::enumerate();
    if interfaces.is_empty() {
        println!("  No network interfaces found (non-Linux or container)");
    } else {
        for iface in &interfaces {
            println!(
                "  Interface: {} ({:?}) — {:?}{}",
                iface.name,
                iface.kind,
                iface.state,
                iface.mac_addr.as_deref().map(|m| format!(" [{}]", m)).unwrap_or_default()
            );
        }
    }

    // DNS resolver setup
    let resolver = DnsResolver::from_resolv_conf();
    println!("  DNS nameservers: {}", resolver.nameservers.join(", "));

    println!("  Network service ready.");

    // Main loop: re-probe connectivity every 30s and publish changes
    let mut last_connectivity = ConnectivityLevel::None;
    loop {
        let status = NetworkStatus::probe();

        if status.connectivity != last_connectivity {
            let event = match status.connectivity {
                ConnectivityLevel::Full => "network.online",
                ConnectivityLevel::LanOnly => "network.lan",
                ConnectivityLevel::Local => "network.local",
                ConnectivityLevel::None => "network.offline",
            };

            log::info!(
                "Connectivity changed: {:?} → {:?} | fabric={} internet={}",
                last_connectivity,
                status.connectivity,
                status.fabric_reachable,
                status.internet_reachable,
            );

            bus.publish(event, serde_json::json!({
                "connectivity": format!("{:?}", status.connectivity),
                "interfaces": status.active_interfaces,
                "fabric": status.fabric_reachable,
                "internet": status.internet_reachable,
            }));

            last_connectivity = status.connectivity;
        } else {
            log::debug!(
                "Network OK: {:?} | active interfaces: {}",
                status.connectivity,
                status.active_interfaces.join(", ")
            );
        }

        std::thread::sleep(Duration::from_secs(30));
    }
}
