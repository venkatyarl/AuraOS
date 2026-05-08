//! Individual setup steps

use crate::{SetupConfig, FabricMode, LlmBackend};

#[derive(Debug, Clone, PartialEq)]
pub enum SetupStep {
    Welcome,
    NodeIdentity,
    NetworkScan,
    OwnerAccount,
    FabricSetup,
    CompanionConfig,
    Review,
    Done,
}

impl SetupStep {
    pub fn next(&self) -> Option<SetupStep> {
        match self {
            SetupStep::Welcome => Some(SetupStep::NodeIdentity),
            SetupStep::NodeIdentity => Some(SetupStep::NetworkScan),
            SetupStep::NetworkScan => Some(SetupStep::OwnerAccount),
            SetupStep::OwnerAccount => Some(SetupStep::FabricSetup),
            SetupStep::FabricSetup => Some(SetupStep::CompanionConfig),
            SetupStep::CompanionConfig => Some(SetupStep::Review),
            SetupStep::Review => Some(SetupStep::Done),
            SetupStep::Done => None,
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            SetupStep::Welcome => "Welcome to AuraOS",
            SetupStep::NodeIdentity => "Name this device",
            SetupStep::NetworkScan => "Connect to network",
            SetupStep::OwnerAccount => "Create your account",
            SetupStep::FabricSetup => "Join or create a fleet",
            SetupStep::CompanionConfig => "Meet your AI companion",
            SetupStep::Review => "Review settings",
            SetupStep::Done => "Setup complete!",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            SetupStep::Welcome => "Let's get AuraOS set up. This takes about 5 minutes.",
            SetupStep::NodeIdentity => "Give this device a name so it shows up in your fleet.",
            SetupStep::NetworkScan => "AuraOS needs network access for updates and fleet discovery.",
            SetupStep::OwnerAccount => "Your account has no password — the OS knows it's you.",
            SetupStep::FabricSetup => "AuraOS devices form a mesh. They share compute and data.",
            SetupStep::CompanionConfig => "Your AI companion is always on-device, always private.",
            SetupStep::Review => "Everything looks good? Let's go.",
            SetupStep::Done => "AuraOS is ready. Walk up whenever you want to use it.",
        }
    }
}

/// Result of running a setup step
#[derive(Debug)]
pub enum StepResult {
    /// Step completed with config changes applied
    Complete,
    /// Step skipped (optional step)
    Skipped,
    /// Step failed but can retry
    Failed(String),
    /// Abort setup entirely
    Abort,
}

/// Run the welcome step (just display info, no config)
pub fn run_welcome() -> StepResult {
    println!();
    println!("  ╔══════════════════════════════════════════╗");
    println!("  ║           Welcome to AuraOS              ║");
    println!("  ║                                          ║");
    println!("  ║  The OS that knows who you are.          ║");
    println!("  ║  No passwords. No lock screens.          ║");
    println!("  ║  Just walk up and start working.         ║");
    println!("  ╚══════════════════════════════════════════╝");
    println!();
    StepResult::Complete
}

/// Run node identity step
pub fn run_node_identity(config: &mut SetupConfig, proposed: Option<&str>) -> StepResult {
    if let Some(name) = proposed {
        let name = name.trim().to_lowercase().replace(' ', "-");
        if name.is_empty() || name.len() > 63 {
            return StepResult::Failed("Node name must be 1–63 characters".to_string());
        }
        config.node_name = name;
        log::info!("Node identity set: {}", config.node_name);
        StepResult::Complete
    } else {
        log::info!("Using default node name: {}", config.node_name);
        StepResult::Complete
    }
}

/// Run owner account creation
pub fn run_owner_account(config: &mut SetupConfig, name: &str, display_name: &str) -> StepResult {
    let name = name.trim();
    if name.is_empty() {
        return StepResult::Failed("Name cannot be empty".to_string());
    }
    config.owner_name = name.to_lowercase().replace(' ', "_");
    config.owner_display_name = if display_name.trim().is_empty() {
        name.to_string()
    } else {
        display_name.trim().to_string()
    };
    log::info!("Owner account: {} ({})", config.owner_display_name, config.owner_name);
    StepResult::Complete
}

/// Run fabric setup step
pub fn run_fabric_setup(config: &mut SetupConfig, mode: FabricMode) -> StepResult {
    config.fabric_mode = mode;
    log::info!("Fabric mode: {:?}", config.fabric_mode);
    StepResult::Complete
}

/// Run companion config step
pub fn run_companion_config(
    config: &mut SetupConfig,
    companion_name: Option<&str>,
    personality: Option<&str>,
    backend: Option<LlmBackend>,
) -> StepResult {
    if let Some(n) = companion_name {
        let n = n.trim();
        if !n.is_empty() {
            config.companion_name = n.to_string();
        }
    }
    if let Some(p) = personality {
        config.companion_personality = p.to_string();
    }
    if let Some(b) = backend {
        config.llm_backend = b;
    }
    log::info!(
        "Companion: {} ({}) via {:?}",
        config.companion_name, config.companion_personality, config.llm_backend
    );
    StepResult::Complete
}
