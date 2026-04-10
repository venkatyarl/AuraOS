//! AuraOS Network Service
//!
//! Phase 1: Network management via Linux system APIs
//! Monitors interfaces, manages connections, resolves DNS.
//!
//! Phase 4: Custom userspace TCP/IP stack using smoltcp or similar.

pub mod interface;
pub mod dns;
pub mod status;

pub use interface::{NetworkInterface, InterfaceKind, InterfaceState};
pub use dns::DnsResolver;
pub use status::{NetworkStatus, ConnectivityLevel};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("interface not found: {0}")]
    InterfaceNotFound(String),
    #[error("DNS resolution failed for {hostname}: {reason}")]
    DnsFailure { hostname: String, reason: String },
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
