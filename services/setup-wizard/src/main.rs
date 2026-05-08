//! AuraOS Setup Wizard daemon
//!
//! Runs on first boot. Writes /opt/auraos/settings/setup.done when complete.
//! Can run in two modes:
//!   --interactive  : Reads stdin for guided CLI setup (first boot)
//!   --auto         : Uses defaults with env overrides (Docker/CI)

use aura_services_setup_wizard::{
    is_setup_complete, mark_setup_complete,
    steps::{SetupStep, StepResult, run_welcome, run_node_identity,
            run_owner_account, run_fabric_setup, run_companion_config},
    state::WizardState,
    FabricMode, LlmBackend,
};
use std::io::{self, BufRead, Write};

fn main() {
    env_logger::init();

    if is_setup_complete() {
        log::info!("Setup already complete — exiting");
        println!("AuraOS: setup already complete.");
        return;
    }

    let args: Vec<String> = std::env::args().collect();
    let auto_mode = args.contains(&"--auto".to_string());

    if auto_mode {
        run_auto_setup();
    } else {
        run_interactive_setup();
    }
}

/// Auto mode: use defaults and env vars — for Docker and CI
fn run_auto_setup() {
    println!("AuraOS Setup Wizard — auto mode");

    let node_name = std::env::var("AURA_NODE_NAME")
        .unwrap_or_else(|_| hostname());
    let owner_name = std::env::var("AURA_OWNER_NAME")
        .unwrap_or_else(|_| "owner".to_string());
    let owner_display = std::env::var("AURA_OWNER_DISPLAY")
        .unwrap_or_else(|_| "Owner".to_string());
    let companion = std::env::var("AURA_COMPANION_NAME")
        .unwrap_or_else(|_| "Aura".to_string());

    let mut state = WizardState::new();
    state.config.node_name = node_name.clone();
    state.config.owner_name = owner_name.clone();
    state.config.owner_display_name = owner_display.clone();
    state.config.companion_name = companion;
    state.config.fabric_mode = FabricMode::Solo;
    state.config.llm_backend = LlmBackend::Local;

    println!("  Node:       {}", state.config.node_name);
    println!("  Owner:      {}", state.config.owner_display_name);
    println!("  Companion:  {}", state.config.companion_name);
    println!("  Fabric:     Solo (no fleet)");
    println!("  LLM:        Local");

    apply_config(&state);

    match mark_setup_complete(&node_name) {
        Ok(_) => println!("\nSetup complete! AuraOS is ready."),
        Err(e) => {
            eprintln!("Warning: could not write setup.done: {}", e);
            // Non-fatal — continue anyway
        }
    }
}

/// Interactive mode: guided CLI prompts
fn run_interactive_setup() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    println!();
    println!("  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("     AuraOS First-Boot Setup");
    println!("  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    let mut state = WizardState::load_or_new();
    let mut step = SetupStep::Welcome;

    loop {
        println!("  ── {} ──", step.title());
        println!("  {}", step.description());
        println!();

        let result = match &step {
            SetupStep::Welcome => run_welcome(),

            SetupStep::NodeIdentity => {
                print!("  Device name [{}]: ", state.config.node_name);
                io::stdout().flush().ok();
                let input = lines.next()
                    .and_then(|l| l.ok())
                    .unwrap_or_default();
                let proposed = if input.trim().is_empty() { None } else { Some(input.as_str()) };
                run_node_identity(&mut state.config, proposed)
            }

            SetupStep::NetworkScan => {
                // Scan available interfaces
                scan_and_show_network();
                StepResult::Complete
            }

            SetupStep::OwnerAccount => {
                print!("  Your name: ");
                io::stdout().flush().ok();
                let name = lines.next()
                    .and_then(|l| l.ok())
                    .unwrap_or_else(|| "owner".to_string());

                print!("  Display name [{}]: ", name.trim());
                io::stdout().flush().ok();
                let display = lines.next()
                    .and_then(|l| l.ok())
                    .unwrap_or_default();

                run_owner_account(&mut state.config, &name, &display)
            }

            SetupStep::FabricSetup => {
                println!("  Options:");
                println!("    1) Create new fleet (this is the first node)");
                println!("    2) Join existing fleet");
                println!("    3) Solo mode (no fleet)");
                print!("  Choice [1]: ");
                io::stdout().flush().ok();

                let choice = lines.next()
                    .and_then(|l| l.ok())
                    .unwrap_or_default();

                let mode = match choice.trim() {
                    "2" => {
                        print!("  Hub address (e.g. 192.168.1.100:51900): ");
                        io::stdout().flush().ok();
                        let addr = lines.next()
                            .and_then(|l| l.ok())
                            .unwrap_or_else(|| "192.168.5.100:51900".to_string());
                        FabricMode::JoinExisting { hub_addr: addr.trim().to_string() }
                    }
                    "3" => FabricMode::Solo,
                    _ => FabricMode::CreateNew,
                };

                run_fabric_setup(&mut state.config, mode)
            }

            SetupStep::CompanionConfig => {
                print!("  What should I call your companion? [Aura]: ");
                io::stdout().flush().ok();
                let name = lines.next().and_then(|l| l.ok()).unwrap_or_default();
                let companion_name = if name.trim().is_empty() { None } else { Some(name.as_str()) };

                println!("  Personality: casual / formal / playful");
                print!("  Choice [casual]: ");
                io::stdout().flush().ok();
                let personality = lines.next().and_then(|l| l.ok()).unwrap_or_default();
                let personality = match personality.trim() {
                    "formal" | "playful" => Some(personality.trim()),
                    _ => Some("casual"),
                };

                run_companion_config(&mut state.config, companion_name, personality, None)
            }

            SetupStep::Review => {
                println!("  ┌─────────────────────────────────────────┐");
                println!("  │  Configuration Summary                   │");
                println!("  ├─────────────────────────────────────────┤");
                println!("  │  Node:      {:32} │", state.config.node_name);
                println!("  │  Owner:     {:32} │", state.config.owner_display_name);
                println!("  │  Companion: {:32} │", state.config.companion_name);
                println!("  │  Fabric:    {:32} │", fabric_label(&state.config.fabric_mode));
                println!("  └─────────────────────────────────────────┘");
                println!();
                print!("  Looks good? [Y/n]: ");
                io::stdout().flush().ok();
                let confirm = lines.next().and_then(|l| l.ok()).unwrap_or_default();
                if confirm.trim().eq_ignore_ascii_case("n") {
                    println!("  Starting over...");
                    state = WizardState::new();
                    step = SetupStep::Welcome;
                    continue;
                }
                StepResult::Complete
            }

            SetupStep::Done => {
                apply_config(&state);
                let node_name = state.config.node_name.clone();
                match mark_setup_complete(&node_name) {
                    Ok(_) => {
                        println!();
                        println!("  ✓ AuraOS is ready!");
                        println!("  Walk up whenever you're ready to use it.");
                        println!();
                    }
                    Err(e) => eprintln!("  Warning: {}", e),
                }
                break;
            }
        };

        match result {
            StepResult::Complete | StepResult::Skipped => {
                state.save().ok();
                if let Some(next) = step.next() {
                    step = next;
                } else {
                    break;
                }
            }
            StepResult::Failed(msg) => {
                println!("  Error: {}. Please try again.", msg);
            }
            StepResult::Abort => {
                eprintln!("  Setup aborted.");
                std::process::exit(1);
            }
        }
    }
}

fn apply_config(state: &WizardState) {
    // Write node config
    let node_cfg = format!(
        "node_name={}\nowner={}\ncompanion_name={}\nfabric_mode={:?}\n",
        state.config.node_name,
        state.config.owner_name,
        state.config.companion_name,
        state.config.fabric_mode,
    );
    std::fs::create_dir_all("/opt/auraos/settings").ok();
    std::fs::write("/opt/auraos/settings/node.conf", node_cfg).ok();

    // Write owner user stub
    let user_json = serde_json::json!({
        "id": 1,
        "name": state.config.owner_name,
        "display_name": state.config.owner_display_name,
        "avatar": { "type": "Initials", "text": first_char(&state.config.owner_display_name), "r": 100, "g": 149, "b": 237 },
        "role": "Owner",
        "face_enrolled": false,
        "face_angles": 0,
        "voice_enrolled": false,
        "voice_phrases": 0,
        "phone_paired": false,
        "phone_name": null,
        "typing_pattern": false,
        "custom_gesture": false,
        "pin_set": false,
        "recovery_key": false,
        "theme": "aura-dark",
        "language": state.config.language,
        "timezone": state.config.timezone,
        "companion_name": state.config.companion_name,
        "companion_voice": "nova",
        "companion_personality": state.config.companion_personality,
        "dominant_hand": "Right",
        "text_size": "Medium",
        "reduce_motion": false,
        "high_contrast": false,
        "notification_level": "All",
        "created_at": now_secs(),
        "last_active_at": now_secs(),
        "login_count": 0
    });
    std::fs::create_dir_all("/var/lib/auraos/users").ok();
    std::fs::write(
        "/var/lib/auraos/users/1.profile.json",
        serde_json::to_string_pretty(&user_json).unwrap()
    ).ok();

    log::info!("Setup config applied for node '{}'", state.config.node_name);
}

fn scan_and_show_network() {
    // Read /sys/class/net to show available interfaces
    if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
        let ifaces: Vec<String> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n != "lo")
            .collect();

        if ifaces.is_empty() {
            println!("  No network interfaces found.");
        } else {
            println!("  Found interfaces:");
            for iface in &ifaces {
                let state = std::fs::read_to_string(format!("/sys/class/net/{}/operstate", iface))
                    .unwrap_or_else(|_| "unknown".to_string());
                println!("    • {} — {}", iface, state.trim());
            }
        }
    }
    println!("  Network configuration is managed by aura-network service.");
}

fn fabric_label(mode: &FabricMode) -> String {
    match mode {
        FabricMode::CreateNew => "Create new fleet".to_string(),
        FabricMode::JoinExisting { hub_addr } => format!("Join {}", hub_addr),
        FabricMode::Solo => "Solo (no fleet)".to_string(),
    }
}

fn first_char(s: &str) -> String {
    s.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "?".to_string())
}

fn hostname() -> String {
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
