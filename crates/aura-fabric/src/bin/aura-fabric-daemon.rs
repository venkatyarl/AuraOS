//! AuraOS Fabric Daemon
//!
//! Runs as a background service, continuously discovering hubs on the network
//! and maintaining the routing table for app logic calls.
//!
//! Usage: aura-fabric-daemon [--subnet 192.168.5.0/24]

use aura_fabric::{FabricDiscovery, FabricRouter, HubNode, TrustTier};
use std::net::IpAddr;
use std::time::Duration;

fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    let subnet = args.windows(2)
        .find(|w| w[0] == "--subnet")
        .map(|w| w[1].as_str())
        .unwrap_or("192.168.5.0/24");

    println!("AuraOS Fabric Daemon starting...");
    println!("  Subnet: {subnet}");
    println!("  Scanning for hubs...");

    let mut router = FabricRouter::new("aura".to_string());

    // Main discovery + routing loop
    loop {
        // In Phase 1: scan known fleet nodes from ForgeFleet config
        // In Phase 4: use AuraOS mDNS multicast discovery
        let discovered = scan_for_hubs(subnet);

        for hub in discovered {
            println!(
                "  Hub discovered: {} ({}) — {}ms latency, {:.0}% load",
                hub.name, hub.ip, hub.latency_ms, hub.load * 100.0
            );
        }

        let status = router.status();
        log::debug!(
            "Fabric status: {} active sessions, {} in fallback",
            status.active_hub_sessions,
            status.local_fallback_sessions
        );

        std::thread::sleep(Duration::from_secs(30));
    }
}

/// Scan for AuraOS hub nodes on the network
/// Phase 1: check known ForgeFleet nodes for AuraOS hub bundles
/// Phase 4: mDNS multicast "_auraos-hub._tcp.local"
fn scan_for_hubs(subnet: &str) -> Vec<HubNode> {
    // Known fleet nodes from ForgeFleet config
    let known_fleet: Vec<(&str, &str, u64)> = vec![
        ("james",    "192.168.5.108", 5),
        ("marcus",   "192.168.5.102", 8),
        ("sophie",   "192.168.5.103", 10),
        ("priya",    "192.168.5.104", 7),
        ("duncan",   "192.168.5.114", 6),
        ("lily",     "192.168.5.113", 6),
        ("logan",    "192.168.5.111", 6),
        ("veronica", "192.168.5.112", 6),
    ];

    known_fleet.into_iter().filter_map(|(name, ip_str, latency)| {
        let ip: IpAddr = ip_str.parse().ok()?;

        // Probe: try TCP connect to Fabric port 51900
        let reachable = std::net::TcpStream::connect_timeout(
            &std::net::SocketAddr::new(ip, 51900),
            Duration::from_millis(500),
        ).is_ok();

        Some(HubNode {
            id: format!("{name}-hub"),
            name: name.to_string(),
            ip,
            port: 51900,
            accepts_tier: TrustTier::Personal,
            installed_bundles: vec![], // populated via handshake
            load: 0.0,
            latency_ms: latency,
            auraos_version: "0.1.0".to_string(),
            reachable,
        })
    }).collect()
}
