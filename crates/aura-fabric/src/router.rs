use std::collections::HashMap;
use crate::discovery::{FabricDiscovery, RoutingDecision};
use crate::session::FabricSession;
use crate::trust::TrustTier;

/// The Fabric Router — the OS's single point of contact for routing app logic calls.
///
/// When the OS agent needs to run app logic, it goes through the router:
/// 1. Router checks the decision tree (MCP → Hub Service → Local)
/// 2. Router maintains sessions with active hubs
/// 3. Router transparently falls back to local if hub goes offline
/// 4. Router syncs data back when hub reconnects
pub struct FabricRouter {
    discovery: FabricDiscovery,
    /// Active sessions indexed by bundle_id
    sessions: HashMap<String, FabricSession>,
}

impl FabricRouter {
    pub fn new(user_identity: String) -> Self {
        Self {
            discovery: FabricDiscovery::new(user_identity),
            sessions: HashMap::new(),
        }
    }

    /// Route a call for an app intent — returns where it will run
    pub fn route_intent(
        &mut self,
        bundle_id: &str,
        intent_name: &str,
        mcp_endpoint: Option<&str>,
        mcp_method: Option<&str>,
        max_latency_ms: u64,
    ) -> RoutingDecision {
        self.discovery.route(
            bundle_id,
            intent_name,
            mcp_endpoint,
            mcp_method,
            max_latency_ms,
        )
    }

    /// Get or create a session for a bundle
    pub fn get_session(&mut self, bundle_id: &str, hub_id: &str, tier: TrustTier) -> &FabricSession {
        self.sessions
            .entry(bundle_id.to_string())
            .or_insert_with(|| FabricSession::new(hub_id.to_string(), bundle_id.to_string(), tier))
    }

    /// Handle hub going offline — transition all its sessions to local fallback
    pub fn hub_offline(&mut self, hub_id: &str, reason: &str) {
        for session in self.sessions.values_mut() {
            if session.hub_id == hub_id {
                session.fallback(reason.to_string());
            }
        }
    }

    /// Handle hub coming back online — reconnect sessions
    pub fn hub_online(&mut self, hub_id: &str) {
        for session in self.sessions.values_mut() {
            if session.hub_id == hub_id {
                session.reconnect();
            }
        }
    }

    /// Summary of current routing state (for debugging/UI)
    pub fn status(&self) -> RouterStatus {
        let active = self.sessions.values().filter(|s| s.is_active()).count();
        let fallback = self.sessions.values()
            .filter(|s| matches!(s.state, crate::session::SessionState::LocalFallback { .. }))
            .count();

        RouterStatus {
            active_hub_sessions: active,
            local_fallback_sessions: fallback,
            total_sessions: self.sessions.len(),
        }
    }
}

#[derive(Debug)]
pub struct RouterStatus {
    pub active_hub_sessions: usize,
    pub local_fallback_sessions: usize,
    pub total_sessions: usize,
}
