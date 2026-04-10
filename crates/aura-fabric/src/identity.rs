use serde::{Deserialize, Serialize};

/// A user's AuraOS identity — used for trust negotiation across the Fabric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraIdentity {
    /// Unique user ID (stable across devices)
    pub user_id: String,
    /// Display name
    pub name: String,
    /// Public key for identity verification
    pub public_key: Vec<u8>,
    /// Which hubs this identity owns (personal tier)
    pub owned_hubs: Vec<String>,
    /// Groups this identity belongs to (family/institutional tier)
    pub groups: Vec<IdentityGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityGroup {
    pub group_id: String,
    pub name: String,
    pub kind: GroupKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GroupKind {
    Family,
    Organization { org_id: String },
}
