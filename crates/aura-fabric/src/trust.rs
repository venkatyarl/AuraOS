use serde::{Deserialize, Serialize};

/// The four trust tiers that govern who can use whose hub
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum TrustTier {
    /// Tier 1 — Personal: your own hubs only. Full trust, always connected.
    /// Example: your Mac + your 4 home agent computers
    Personal = 1,

    /// Tier 2 — Family/Shared: trusted group sharing a hub cluster.
    /// Example: family members sharing home hubs
    /// Policy: set by hub owner, applied to all family members
    Family = 2,

    /// Tier 3 — Institutional: office, school, organization.
    /// Example: employee's laptop uses office agent computers
    /// Policy: controlled by IT/admin
    Institutional = 3,

    /// Tier 4 — Guest: temporary, session-limited, revocable.
    /// Example: visiting a friend's house, using their hub for one session
    /// Policy: explicit approval required, no personal data exposed to hub
    Guest = 4,
}

impl TrustTier {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Personal),
            2 => Some(Self::Family),
            3 => Some(Self::Institutional),
            4 => Some(Self::Guest),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Personal => "Personal",
            Self::Family => "Family",
            Self::Institutional => "Institutional",
            Self::Guest => "Guest",
        }
    }

    /// Whether this tier allows the hub to see app data
    pub fn data_visible_to_hub(&self) -> bool {
        match self {
            Self::Personal | Self::Family => true,
            Self::Institutional | Self::Guest => false, // task only, no personal data
        }
    }
}

/// A trust relationship between a user identity and a hub
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustRelationship {
    pub user_identity: String,
    pub hub_id: String,
    pub tier: TrustTier,
    /// Unix timestamp when this relationship was established
    pub established_at: u64,
    /// Unix timestamp when this relationship expires (None = permanent)
    pub expires_at: Option<u64>,
    /// Whether the hub owner must re-approve on each session (guest mode)
    pub requires_approval: bool,
}

impl TrustRelationship {
    pub fn is_expired(&self, now: u64) -> bool {
        self.expires_at.map(|exp| now > exp).unwrap_or(false)
    }
}
