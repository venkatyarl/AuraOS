//! Network connectivity status monitoring

use crate::interface::{NetworkInterface, InterfaceKind, InterfaceState};

/// Overall network connectivity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConnectivityLevel {
    /// No interfaces up
    None,
    /// Interface up but no IP / no internet
    Local,
    /// Can reach local LAN (Fabric mesh available)
    LanOnly,
    /// Full internet connectivity
    Full,
}

/// Current network status snapshot
#[derive(Debug, Clone)]
pub struct NetworkStatus {
    pub connectivity: ConnectivityLevel,
    pub active_interfaces: Vec<String>,
    pub fabric_reachable: bool,
    pub internet_reachable: bool,
}

impl NetworkStatus {
    /// Compute network status from current interface list
    pub fn probe() -> Self {
        let interfaces = NetworkInterface::enumerate();
        let active: Vec<&NetworkInterface> = interfaces.iter().filter(|i| i.is_usable()).collect();

        let fabric_reachable = check_fabric_reachability();
        let internet_reachable = check_internet_reachability();

        let connectivity = if active.is_empty() {
            ConnectivityLevel::None
        } else if internet_reachable {
            ConnectivityLevel::Full
        } else if fabric_reachable {
            ConnectivityLevel::LanOnly
        } else {
            ConnectivityLevel::Local
        };

        NetworkStatus {
            connectivity,
            active_interfaces: active.iter().map(|i| i.name.clone()).collect(),
            fabric_reachable,
            internet_reachable,
        }
    }

    pub fn is_online(&self) -> bool {
        self.connectivity >= ConnectivityLevel::LanOnly
    }
}

/// TCP probe to the ForgeFleet leader (Taylor, 192.168.5.100)
fn check_fabric_reachability() -> bool {
    std::net::TcpStream::connect_timeout(
        &"192.168.5.100:51900".parse().unwrap(),
        std::time::Duration::from_millis(300),
    )
    .is_ok()
}

/// DNS probe to check internet connectivity
fn check_internet_reachability() -> bool {
    // Try to connect to Cloudflare DNS (1.1.1.1:53) as a connectivity check
    std::net::TcpStream::connect_timeout(
        &"1.1.1.1:53".parse().unwrap(),
        std::time::Duration::from_millis(1000),
    )
    .is_ok()
}
