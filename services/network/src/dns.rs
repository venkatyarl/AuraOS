//! DNS resolution via /etc/resolv.conf and system resolver

use crate::NetworkError;
use std::net::IpAddr;

/// Simple DNS resolver that delegates to the system resolver
pub struct DnsResolver {
    pub nameservers: Vec<String>,
}

impl DnsResolver {
    /// Create a resolver by reading /etc/resolv.conf
    pub fn from_resolv_conf() -> Self {
        let nameservers = parse_resolv_conf()
            .unwrap_or_else(|| vec!["8.8.8.8".into(), "1.1.1.1".into()]);
        Self { nameservers }
    }

    /// Resolve a hostname to IP addresses using the system resolver.
    /// Phase 1: shells out to `getent hosts`. Phase 4: async RFC 1035 client.
    pub fn resolve(&self, hostname: &str) -> Result<Vec<IpAddr>, NetworkError> {
        use std::process::Command;

        let output = Command::new("getent")
            .args(["hosts", hostname])
            .output()
            .map_err(|e| NetworkError::DnsFailure {
                hostname: hostname.to_string(),
                reason: e.to_string(),
            })?;

        if !output.status.success() {
            return Err(NetworkError::DnsFailure {
                hostname: hostname.to_string(),
                reason: "not found".into(),
            });
        }

        let addrs: Vec<IpAddr> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| {
                line.split_whitespace()
                    .next()
                    .and_then(|ip| ip.parse().ok())
            })
            .collect();

        if addrs.is_empty() {
            return Err(NetworkError::DnsFailure {
                hostname: hostname.to_string(),
                reason: "no addresses returned".into(),
            });
        }

        Ok(addrs)
    }

    /// Resolve to a single IP (prefers IPv4)
    pub fn resolve_one(&self, hostname: &str) -> Result<IpAddr, NetworkError> {
        let addrs = self.resolve(hostname)?;
        addrs
            .iter()
            .find(|a| a.is_ipv4())
            .or_else(|| addrs.first())
            .copied()
            .ok_or_else(|| NetworkError::DnsFailure {
                hostname: hostname.to_string(),
                reason: "no addresses".into(),
            })
    }
}

fn parse_resolv_conf() -> Option<Vec<String>> {
    let content = std::fs::read_to_string("/etc/resolv.conf").ok()?;
    let servers: Vec<String> = content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.starts_with("nameserver") {
                line.split_whitespace().nth(1).map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();
    if servers.is_empty() { None } else { Some(servers) }
}
