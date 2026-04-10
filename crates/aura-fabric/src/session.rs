use serde::{Deserialize, Serialize};
use crate::trust::TrustTier;

/// States of a Fabric session between human-centric OS and a hub
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SessionState {
    /// Scanning for hubs on the network
    Discovering,
    /// Negotiating trust tier and identity
    Authenticating,
    /// Connected and routing calls to hub
    Active,
    /// Hub is temporarily unreachable, buffering calls
    Degraded,
    /// Fell back to local execution (hub gone)
    LocalFallback { reason: String },
    /// Session explicitly closed
    Closed,
}

/// An active Fabric session between this device and a hub
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FabricSession {
    pub session_id: String,
    pub hub_id: String,
    pub bundle_id: String,
    pub trust_tier: TrustTier,
    pub state: SessionState,
    /// Session start time (unix timestamp)
    pub started_at: u64,
    /// Last successful call to hub (unix timestamp)
    pub last_active: u64,
    /// Number of calls routed to hub in this session
    pub calls_routed: u64,
    /// Number of calls that fell back to local
    pub calls_local_fallback: u64,
}

impl FabricSession {
    pub fn new(hub_id: String, bundle_id: String, trust_tier: TrustTier) -> Self {
        let now = 0; // real impl uses system time
        Self {
            session_id: uuid::Uuid::new_v4().to_string(),
            hub_id,
            bundle_id,
            trust_tier,
            state: SessionState::Authenticating,
            started_at: now,
            last_active: now,
            calls_routed: 0,
            calls_local_fallback: 0,
        }
    }

    pub fn is_active(&self) -> bool {
        self.state == SessionState::Active
    }

    /// Transition to local fallback (hub went offline)
    pub fn fallback(&mut self, reason: String) {
        self.state = SessionState::LocalFallback { reason };
    }

    /// Hub came back online — reconnect
    pub fn reconnect(&mut self) {
        self.state = SessionState::Active;
    }
}
