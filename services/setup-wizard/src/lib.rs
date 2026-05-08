//! AuraOS First-Boot Setup Wizard
//!
//! Runs once after a fresh install. Guides the owner through:
//! 1. Node identity (name this device)
//! 2. Network setup (WiFi / Ethernet scan)
//! 3. Owner account creation (name + optional biometric enrollment)
//! 4. Fabric mesh (join or create a fleet)
//! 5. AI companion preferences (name, personality, LLM backend)
//! 6. Review and confirm
//!
//! When complete, writes /opt/auraos/settings/setup.done and exits.
//! aura-init detects setup.done and skips wizard on subsequent boots.

use serde::{Serialize, Deserialize};

pub mod steps;
pub mod state;

pub const SETUP_DONE_PATH: &str = "/opt/auraos/settings/setup.done";
pub const SETUP_STATE_PATH: &str = "/opt/auraos/settings/setup-state.json";

/// Whether first-boot setup has been completed
pub fn is_setup_complete() -> bool {
    std::path::Path::new(SETUP_DONE_PATH).exists()
}

/// Mark setup as complete
pub fn mark_setup_complete(node_name: &str) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all("/opt/auraos/settings")?;
    let mut f = std::fs::File::create(SETUP_DONE_PATH)?;
    writeln!(f, "setup_complete=true")?;
    writeln!(f, "node_name={}", node_name)?;
    writeln!(f, "completed_at={}", now_secs())?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetupConfig {
    pub node_name: String,
    pub owner_name: String,
    pub owner_display_name: String,
    pub timezone: String,
    pub language: String,
    pub companion_name: String,
    pub companion_personality: String,
    pub fabric_mode: FabricMode,
    pub llm_backend: LlmBackend,
}

impl Default for SetupConfig {
    fn default() -> Self {
        Self {
            node_name: default_node_name(),
            owner_name: String::new(),
            owner_display_name: String::new(),
            timezone: "UTC".to_string(),
            language: "en-US".to_string(),
            companion_name: "Aura".to_string(),
            companion_personality: "casual".to_string(),
            fabric_mode: FabricMode::CreateNew,
            llm_backend: LlmBackend::Local,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum FabricMode {
    /// Create a new fabric mesh (first node in a fleet)
    CreateNew,
    /// Join an existing fabric mesh
    JoinExisting { hub_addr: String },
    /// Solo mode — no fabric, standalone device
    Solo,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum LlmBackend {
    /// Use local models (low power devices)
    Local,
    /// Use fleet inference (when fabric is available)
    Fleet,
    /// Use cloud API (requires API key)
    Cloud { provider: String },
}

fn default_node_name() -> String {
    // Try to get hostname, fall back to "aura-node"
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "aura-node".to_string())
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
