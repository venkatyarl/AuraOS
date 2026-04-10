use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use crate::trust::TrustTier;

/// A hub node discovered on the Fabric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HubNode {
    /// Unique hub identifier (derived from hardware + AuraOS identity)
    pub id: String,
    /// Human-readable name (e.g. "James", "Office Hub", "Dad's Server")
    pub name: String,
    /// Network address
    pub ip: IpAddr,
    /// Fabric protocol port
    pub port: u16,
    /// Trust tier this hub is willing to accept
    pub accepts_tier: TrustTier,
    /// Bundle IDs this hub has installed (what apps it can run)
    pub installed_bundles: Vec<String>,
    /// Current load (0.0 = idle, 1.0 = fully loaded)
    pub load: f32,
    /// Measured round-trip latency in milliseconds
    pub latency_ms: u64,
    /// AuraOS version running on this hub
    pub auraos_version: String,
    /// Whether this hub is online and reachable
    pub reachable: bool,
}

impl HubNode {
    /// Whether this hub can serve a specific app bundle
    pub fn can_serve(&self, bundle_id: &str) -> bool {
        self.reachable && self.installed_bundles.iter().any(|b| b == bundle_id)
    }

    /// Score this hub for a given task (lower = better)
    /// Considers latency and load
    pub fn score(&self) -> f64 {
        let latency_score = self.latency_ms as f64;
        let load_score = self.load as f64 * 1000.0;
        latency_score + load_score
    }
}

/// The OS decision tree for routing a task
#[derive(Debug, Clone)]
pub enum RoutingDecision {
    /// Use MCP — fastest, always current, no app needed
    UseMcp { endpoint: String, method: String },
    /// Use hub's Service Layer — direct call, no UI
    UseHub { hub: HubNode, bundle_id: String },
    /// Use Intent Layer — headless UI automation on hub
    UseHubIntent { hub: HubNode, bundle_id: String },
    /// Fall back to local execution
    RunLocally { reason: String },
}

/// Discovers AuraOS hub nodes on the network
pub struct FabricDiscovery {
    /// Known hubs indexed by hub ID
    known_hubs: HashMap<String, HubNode>,
    /// The current user's identity (for trust negotiation)
    user_identity: String,
}

impl FabricDiscovery {
    pub fn new(user_identity: String) -> Self {
        Self {
            known_hubs: HashMap::new(),
            user_identity,
        }
    }

    /// Add a manually configured hub (e.g. from fleet config)
    pub fn add_known_hub(&mut self, hub: HubNode) {
        self.known_hubs.insert(hub.id.clone(), hub);
    }

    /// Get all hubs that can serve a specific bundle, sorted by score
    pub fn hubs_for_bundle(&self, bundle_id: &str) -> Vec<&HubNode> {
        let mut hubs: Vec<&HubNode> = self.known_hubs
            .values()
            .filter(|h| h.can_serve(bundle_id))
            .collect();
        hubs.sort_by(|a, b| a.score().partial_cmp(&b.score()).unwrap());
        hubs
    }

    /// Find the best hub for a task, following the OS decision tree:
    /// MCP → Service Layer → Intent Layer → Local fallback
    pub fn route(
        &self,
        bundle_id: &str,
        intent_name: &str,
        mcp_endpoint: Option<&str>,
        mcp_method: Option<&str>,
        max_latency_ms: u64,
    ) -> RoutingDecision {

        // 1. MCP first — if available, use it (no app needed at all)
        if let (Some(endpoint), Some(method)) = (mcp_endpoint, mcp_method) {
            return RoutingDecision::UseMcp {
                endpoint: endpoint.to_string(),
                method: method.to_string(),
            };
        }

        // 2. Find best available hub with this bundle
        let hubs = self.hubs_for_bundle(bundle_id);
        if let Some(hub) = hubs.first() {
            if hub.latency_ms <= max_latency_ms {
                // 3. Use Service Layer on hub (direct call, fastest)
                return RoutingDecision::UseHub {
                    hub: (*hub).clone(),
                    bundle_id: bundle_id.to_string(),
                };
            }
        }

        // 4. Fall back to local execution
        RoutingDecision::RunLocally {
            reason: if hubs.is_empty() {
                format!("no hub found with bundle '{}'", bundle_id)
            } else {
                format!("all hubs exceed max latency of {}ms", max_latency_ms)
            },
        }
    }

    /// Simulate a network scan (real impl would use mDNS)
    pub fn scan_results(&self) -> Vec<&HubNode> {
        self.known_hubs.values().filter(|h| h.reachable).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn make_hub(id: &str, bundle: &str, latency: u64, load: f32) -> HubNode {
        HubNode {
            id: id.to_string(),
            name: id.to_string(),
            ip: IpAddr::V4(Ipv4Addr::new(192, 168, 5, 110)),
            port: 51900,
            accepts_tier: TrustTier::Personal,
            installed_bundles: vec![bundle.to_string()],
            load,
            latency_ms: latency,
            auraos_version: "0.1.0".to_string(),
            reachable: true,
        }
    }

    #[test]
    fn mcp_takes_priority_over_hub() {
        let mut discovery = FabricDiscovery::new("venkat".to_string());
        discovery.add_known_hub(make_hub("aura", "com.southwest.flights", 50, 0.1));

        let decision = discovery.route(
            "com.southwest.flights",
            "search_flights",
            Some("https://api.southwest.com/mcp/v1"),
            Some("flights.search"),
            200,
        );

        matches!(decision, RoutingDecision::UseMcp { .. });
    }

    #[test]
    fn routes_to_hub_when_no_mcp() {
        let mut discovery = FabricDiscovery::new("venkat".to_string());
        discovery.add_known_hub(make_hub("aura", "com.southwest.flights", 50, 0.1));

        let decision = discovery.route(
            "com.southwest.flights",
            "search_flights",
            None,
            None,
            200,
        );

        matches!(decision, RoutingDecision::UseHub { .. });
    }

    #[test]
    fn falls_back_to_local_when_no_hub() {
        let discovery = FabricDiscovery::new("venkat".to_string());

        let decision = discovery.route(
            "com.southwest.flights",
            "search_flights",
            None,
            None,
            200,
        );

        matches!(decision, RoutingDecision::RunLocally { .. });
    }
}
