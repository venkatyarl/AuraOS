//! AuraOS App Bundle Manifest
//!
//! Every AuraOS app ships a `manifest.aura` (TOML format) that declares:
//! - Identity & signing
//! - Which layers are present (UI, Intent, Service, Logic, Data)
//! - Declared intents the OS can call directly
//! - Trust & security policies
//! - Fabric hub configuration
//!
//! The manifest drives two compilation outputs:
//!   `app.aura`     — full bundle (human-centric install)
//!   `app-hub.aura` — hub bundle (agent-centric, no UI)

pub mod error;
pub mod bundle;
pub mod validator;
pub mod splitter;

pub use bundle::BundleFlavor;
pub use error::ManifestError;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── Manifest Root ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraManifest {
    pub app: AppMeta,
    pub layers: LayerConfig,
    pub intents: HashMap<String, IntentDecl>,
    pub capabilities: CapabilityDecl,
    pub bus: BusDecl,
    pub trust: TrustPolicy,
    pub security: SecurityPolicy,
    pub fabric: FabricConfig,
    pub mcp: Option<McpConfig>,
}

impl AuraManifest {
    /// Parse a manifest.aura TOML file
    pub fn from_str(s: &str) -> Result<Self, ManifestError> {
        toml::from_str(s).map_err(|e| ManifestError::ParseError(e.to_string()))
    }

    /// Parse from file path
    pub fn from_file(path: &str) -> Result<Self, ManifestError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ManifestError::IoError(e.to_string()))?;
        Self::from_str(&content)
    }

    /// Produce a hub-only version of this manifest (strips UI + Intent layers)
    pub fn to_hub_manifest(&self) -> Self {
        let mut hub = self.clone();
        hub.app.flavor = BundleFlavor::Hub;
        hub.layers.ui = false;
        hub.layers.intent = false;
        hub
    }

    /// Returns true if this manifest supports agent/headless operation
    pub fn supports_agent_mode(&self) -> bool {
        self.trust.agent_mode && (self.layers.service || !self.intents.is_empty())
    }

    /// Returns true if MCP is preferred over app for agent tasks
    pub fn prefers_mcp(&self) -> bool {
        self.mcp.as_ref().map(|m| m.prefer_over_app).unwrap_or(false)
    }
}

// ── App Identity ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppMeta {
    /// Human-readable name
    pub name: String,
    /// Reverse-DNS bundle identifier: com.company.appname
    pub bundle_id: String,
    /// Semantic version
    pub version: String,
    /// Developer certificate identifier
    pub signed_by: String,
    /// Whether this is a full or hub-only bundle
    #[serde(default)]
    pub flavor: BundleFlavor,
    /// Minimum AuraOS version required
    pub min_auraos: Option<String>,
    /// Supports human-centric, agent-centric, or both
    #[serde(default)]
    pub targets: Vec<OsTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OsTarget {
    #[default]
    HumanCentric,
    AgentCentric,
    Both,
}

// ── Layer Configuration ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerConfig {
    /// ① UI Layer — renders for human. Not present in hub bundles.
    #[serde(default = "bool_true")]
    pub ui: bool,
    /// ② Intent Layer — OS sends UI commands (headless UI automation).
    #[serde(default = "bool_true")]
    pub intent: bool,
    /// ③ Service Layer — OS calls app logic directly, no UI needed.
    #[serde(default = "bool_true")]
    pub service: bool,
    /// ④ Logic Layer — core app brain. Present in both full and hub bundles.
    #[serde(default = "bool_true")]
    pub logic: bool,
    /// ⑤ Data Layer — app reads/writes its own data via DEFS.
    #[serde(default = "bool_true")]
    pub data: bool,
}

fn bool_true() -> bool { true }

impl Default for LayerConfig {
    fn default() -> Self {
        Self { ui: true, intent: true, service: true, logic: true, data: true }
    }
}

impl LayerConfig {
    /// Layer config for hub bundles — no UI or intent layer
    pub fn hub_only() -> Self {
        Self { ui: false, intent: false, service: true, logic: true, data: true }
    }
}

// ── Intent Declarations ───────────────────────────────────────────────────────

/// A declared intent the OS can call directly via the Service Layer.
/// This is the contract between the app and the OS agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentDecl {
    /// Input parameter names
    pub params: Vec<String>,
    /// Capabilities this intent requires (e.g. "payment.vault", "calendar.read")
    #[serde(default)]
    pub requires: Vec<String>,
    /// Human-readable description
    pub description: Option<String>,
    /// Expected return type hint
    pub returns: Option<String>,
    /// Whether this intent can run without UI being open
    #[serde(default = "bool_true")]
    pub headless: bool,
}

// ── Trust Policy ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustPolicy {
    /// Allowed network hosts (glob patterns). Empty = no network access.
    #[serde(default)]
    pub network_scope: Vec<String>,
    /// Data capabilities requested (e.g. "calendar.read", "contacts.read")
    #[serde(default)]
    pub data_access: Vec<String>,
    /// Whether the OS agent can control this app in headless mode
    #[serde(default)]
    pub agent_mode: bool,
    /// Whether this app can run with no UI (agent/hub mode)
    #[serde(default)]
    pub headless_mode: bool,
    /// Trust tier required to use this app's hub (1=personal, 2=family, 3=office, 4=guest)
    #[serde(default = "default_trust_tier")]
    pub min_trust_tier: u8,
}

fn default_trust_tier() -> u8 { 1 }

// ── Security Policy ───────────────────────────────────────────────────────────

// ── Capability Declaration ───────────────────────────────────────────────────

/// What capabilities this app needs — shown to user at install time
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CapabilityDecl {
    /// Required capabilities — installation fails if user denies these
    #[serde(default)]
    pub required: Vec<String>,
    /// Optional capabilities — app works without them
    #[serde(default)]
    pub optional: Vec<String>,
}

// ── Bus Declaration ───────────────────────────────────────────────────────────

/// What bus topics this app publishes and subscribes to
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusDecl {
    /// Topics this app publishes events to
    #[serde(default)]
    pub publishes: Vec<String>,
    /// Topics this app subscribes to for events
    #[serde(default)]
    pub subscribes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPolicy {
    /// Block screenshots when running in agent mode
    #[serde(default)]
    pub no_screenshots_in_agent_mode: bool,
    /// Block clipboard access in agent mode
    #[serde(default)]
    pub no_clipboard_in_agent_mode: bool,
    /// Log all network calls for audit
    #[serde(default)]
    pub audit_all_network_calls: bool,
    /// Lock network to trust.network_scope during agent mode
    #[serde(default = "bool_true")]
    pub enforce_network_scope_in_agent_mode: bool,
    /// Whether the app's payment flows go through AuraOS secure vault
    #[serde(default)]
    pub use_payment_vault: bool,
}

// ── Fabric Configuration ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FabricConfig {
    /// Bundle ID of the hub version of this app
    pub hub_bundle_id: Option<String>,
    /// Whether the app can fall back to local execution if no hub is found
    #[serde(default = "bool_true")]
    pub local_fallback: bool,
    /// Whether to sync Data Layer back to hub after offline work
    #[serde(default = "bool_true")]
    pub sync_on_reconnect: bool,
    /// Max acceptable latency to hub before falling back to local (ms)
    #[serde(default = "default_max_latency")]
    pub max_hub_latency_ms: u64,
    /// Which trust tiers can share this app's hub
    /// 1=personal only, 2=family, 3=office, 4=guest
    #[serde(default = "default_fabric_tiers")]
    pub allowed_tiers: Vec<u8>,
}

fn default_max_latency() -> u64 { 200 }
fn default_fabric_tiers() -> Vec<u8> { vec![1] }

impl Default for FabricConfig {
    fn default() -> Self {
        Self {
            hub_bundle_id: None,
            local_fallback: true,
            sync_on_reconnect: true,
            max_hub_latency_ms: 200,
            allowed_tiers: vec![1],
        }
    }
}

// ── MCP Configuration ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfig {
    /// MCP server endpoint for this app's functionality
    pub endpoint: String,
    /// Whether to use MCP instead of the app's own Service Layer when available
    #[serde(default = "bool_true")]
    pub prefer_over_app: bool,
    /// Intents that this MCP can handle (maps intent name → MCP method)
    #[serde(default)]
    pub intent_map: HashMap<String, String>,
}

// ── Example manifest ──────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_MANIFEST: &str = r#"
[app]
name = "Southwest Airlines"
bundle_id = "com.southwest.flights"
version = "1.2.0"
signed_by = "southwest-airlines-developer-cert"
targets = ["human_centric", "agent_centric"]

[layers]
ui = true
intent = true
service = true
logic = true
data = true

[intents.search_flights]
params = ["origin", "dest", "date", "max_price"]
description = "Search available flights"
returns = "Vec<Flight>"
headless = true

[intents.book_flight]
params = ["flight_id"]
requires = ["payment.vault"]
description = "Book a specific flight"
returns = "BookingConfirmation"
headless = true

[trust]
network_scope = ["southwest.com", "*.southwest.com"]
data_access = ["calendar.read", "payment.vault.read"]
agent_mode = true
headless_mode = true
min_trust_tier = 1

[security]
no_screenshots_in_agent_mode = true
no_clipboard_in_agent_mode = true
audit_all_network_calls = true
enforce_network_scope_in_agent_mode = true
use_payment_vault = true

[capabilities]
required = ["fs.read", "network"]
optional = ["camera"]

[bus]
publishes = ["app.*"]
subscribes = ["system.*"]

[fabric]
hub_bundle_id = "com.southwest.flights-hub"
local_fallback = true
sync_on_reconnect = true
max_hub_latency_ms = 150
allowed_tiers = [1, 2, 3, 4]

[mcp]
endpoint = "https://api.southwest.com/mcp/v1"
prefer_over_app = true

[mcp.intent_map]
search_flights = "flights.search"
book_flight = "flights.book"
"#;

    #[test]
    fn parse_example_manifest() {
        let manifest = AuraManifest::from_str(EXAMPLE_MANIFEST).unwrap();
        assert_eq!(manifest.app.bundle_id, "com.southwest.flights");
        assert!(manifest.intents.contains_key("search_flights"));
        assert!(manifest.supports_agent_mode());
        assert!(manifest.prefers_mcp());
    }

    #[test]
    fn hub_manifest_strips_ui_layers() {
        let manifest = AuraManifest::from_str(EXAMPLE_MANIFEST).unwrap();
        let hub = manifest.to_hub_manifest();
        assert!(!hub.layers.ui);
        assert!(!hub.layers.intent);
        assert!(hub.layers.service);
        assert!(hub.layers.logic);
        assert!(hub.layers.data);
        assert_eq!(hub.app.flavor, BundleFlavor::Hub);
    }
}
