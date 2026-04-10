//! Network interface monitoring — reads /sys/class/net and /proc/net/

use std::net::IpAddr;
use std::path::Path;

/// A network interface on the system
#[derive(Debug, Clone)]
pub struct NetworkInterface {
    pub name: String,
    pub kind: InterfaceKind,
    pub state: InterfaceState,
    pub mac_addr: Option<String>,
    pub ip_addrs: Vec<IpAddr>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub mtu: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceKind {
    Ethernet,
    Wifi,
    Loopback,
    Virtual,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceState {
    Up,
    Down,
    Unknown,
}

impl NetworkInterface {
    /// Enumerate all interfaces from /sys/class/net
    pub fn enumerate() -> Vec<Self> {
        let net_path = Path::new("/sys/class/net");
        if !net_path.exists() {
            // macOS or non-Linux — return empty
            return vec![];
        }

        std::fs::read_dir(net_path)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                Self::read_interface(&name)
            })
            .collect()
    }

    fn read_interface(name: &str) -> Option<Self> {
        let base = Path::new("/sys/class/net").join(name);

        let state = std::fs::read_to_string(base.join("operstate"))
            .map(|s| match s.trim() {
                "up" => InterfaceState::Up,
                "down" => InterfaceState::Down,
                _ => InterfaceState::Unknown,
            })
            .unwrap_or(InterfaceState::Unknown);

        let mac_addr = std::fs::read_to_string(base.join("address"))
            .map(|s| s.trim().to_string())
            .ok();

        let mtu = std::fs::read_to_string(base.join("mtu"))
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(1500);

        let rx_bytes = read_stat(&base.join("statistics/rx_bytes"));
        let tx_bytes = read_stat(&base.join("statistics/tx_bytes"));

        let kind = classify_interface(name);

        Some(NetworkInterface {
            name: name.to_string(),
            kind,
            state,
            mac_addr,
            ip_addrs: vec![], // Phase 4: parse /proc/net/if_inet6 and /proc/net/fib_trie
            rx_bytes,
            tx_bytes,
            mtu,
        })
    }

    /// Check if this interface is connected and usable
    pub fn is_usable(&self) -> bool {
        self.state == InterfaceState::Up && self.kind != InterfaceKind::Loopback
    }
}

fn classify_interface(name: &str) -> InterfaceKind {
    if name == "lo" {
        return InterfaceKind::Loopback;
    }
    if name.starts_with("eth") || name.starts_with("en") {
        return InterfaceKind::Ethernet;
    }
    if name.starts_with("wlan") || name.starts_with("wl") {
        return InterfaceKind::Wifi;
    }
    if name.starts_with("veth") || name.starts_with("br") || name.starts_with("docker") {
        return InterfaceKind::Virtual;
    }
    InterfaceKind::Unknown
}

fn read_stat(path: &Path) -> u64 {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_lo() {
        assert_eq!(classify_interface("lo"), InterfaceKind::Loopback);
    }

    #[test]
    fn classify_eth() {
        assert_eq!(classify_interface("eth0"), InterfaceKind::Ethernet);
        assert_eq!(classify_interface("enp3s0"), InterfaceKind::Ethernet);
    }

    #[test]
    fn classify_wifi() {
        assert_eq!(classify_interface("wlan0"), InterfaceKind::Wifi);
        assert_eq!(classify_interface("wlp2s0"), InterfaceKind::Wifi);
    }
}
