//! AuraOS Native Computer-Use Agent Service
//!
//! Connects to the Aura bus as "aura-computer-use".
//! Subscribes to window events, context changes, and user goals.
//! Plans and executes action sequences via bus messages (no injection).

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::{BusMsg, BusOp};
use aura_computer_use::{
    ActionSequence, RecipeStore, ScreenModelEngine,
    execute_sequence,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const LOOP_INTERVAL: Duration = Duration::from_millis(100);
const SAVE_INTERVAL: Duration = Duration::from_secs(300); // 5 minutes
const RECIPE_DIR: &str = ".config/auraos/computer-use";

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Native Computer-Use Agent starting...");

    let mut screen = ScreenModelEngine::new();
    let recipe_path = recipe_file_path();
    let mut recipes = RecipeStore::load(&recipe_path);

    let mut bus = OptionalBusClient::connect("aura-computer-use");
    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    let topics = [
        "window.*",
        "context.changed",
        "agent.goal",
        "notification.added",
        "notification.dismissed",
        "workspace.switched",
        "computeruse.execute_goal",
        "computeruse.screen",
        "computeruse.plan",
        "computeruse.correct",
    ];
    for topic in &topics {
        bus.subscribe(topic);
    }

    println!("  Recipes loaded: {}", recipes.all_recipes().len());
    println!("  Computer-use agent ready.");

    let mut last_save = Instant::now();

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[computer-use] SIGTERM received — saving and shutting down");
            recipes.save(&recipe_path);
            break;
        }

        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    if let Some(topic) = msg.topic.as_deref() {
                        handle_message(&mut screen, &mut bus, &mut recipes, topic, &msg);
                    }
                }
                _ => {}
            }
        }

        if last_save.elapsed() >= SAVE_INTERVAL {
            if recipes.is_dirty() {
                recipes.save(&recipe_path);
                recipes.clear_dirty();
                log::debug!("[computer-use] Auto-saved recipes");
            }
            last_save = Instant::now();
        }

        std::thread::sleep(LOOP_INTERVAL);
    }
}

fn recipe_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(RECIPE_DIR).join("recipes.json")
}

fn handle_message(
    screen: &mut ScreenModelEngine,
    bus: &mut OptionalBusClient,
    recipes: &mut RecipeStore,
    topic: &str,
    msg: &BusMsg,
) {
    match topic {
        // ── Screen model events ────────────────────────────────────────────
        "window.focused"
        | "window.list"
        | "window.created"
        | "window.destroyed"
        | "window.moved"
        | "window.resized"
        | "context.changed"
        | "notification.added"
        | "notification.dismissed"
        | "workspace.switched" => {
            if let Some(ref payload) = msg.payload {
                screen.handle_event(topic, payload);
            }
        }

        // ── User goal (natural language) ───────────────────────────────────
        "agent.goal" => {
            if let Some(ref payload) = msg.payload {
                let goal = payload
                    .as_str()
                    .or_else(|| payload.get("goal").and_then(|v| v.as_str()))
                    .unwrap_or("");
                if !goal.is_empty() {
                    log::info!("[computer-use] Received goal: {}", goal);
                    let seq = aura_computer_use::ActionPlanner::plan(goal, screen.model(), recipes);
                    run_sequence(goal, &seq, screen, bus, recipes);
                }
            }
        }

        // ── Direct execution request ───────────────────────────────────────
        "computeruse.execute_goal" => {
            if let Some(ref id) = msg.id {
                let goal = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("goal"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if goal.is_empty() {
                    bus.reply_err(id, "Missing 'goal' field");
                    return;
                }

                let seq = aura_computer_use::ActionPlanner::plan(goal, screen.model(), recipes);
                let result = run_sequence(goal, &seq, screen, bus, recipes);

                let payload = serde_json::json!({
                    "goal": goal,
                    "success": result.success,
                    "completed_steps": result.completed_steps,
                    "failed_step": result.failed_step,
                    "error": result.error,
                });
                bus.reply_ok(id, payload);
            }
        }

        // ── Screen model query ─────────────────────────────────────────────
        "computeruse.screen" => {
            if let Some(ref id) = msg.id {
                let payload = serde_json::to_value(screen.model()).unwrap_or_default();
                bus.reply_ok(id, payload);
            }
        }

        // ── Planning request (no execution) ────────────────────────────────
        "computeruse.plan" => {
            if let Some(ref id) = msg.id {
                let goal = msg
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("goal"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if goal.is_empty() {
                    bus.reply_err(id, "Missing 'goal' field");
                    return;
                }

                let seq = aura_computer_use::ActionPlanner::plan(goal, screen.model(), recipes);
                let payload = serde_json::to_value(&seq).unwrap_or_default();
                bus.reply_ok(id, payload);
            }
        }

        // ── User correction ────────────────────────────────────────────────
        "computeruse.correct" => {
            if let Some(ref payload) = msg.payload {
                let goal = payload.get("goal").and_then(|v| v.as_str()).unwrap_or("");
                let steps = payload.get("steps");
                if goal.is_empty() {
                    log::warn!("[computer-use] Correct request missing goal");
                    return;
                }
                if let Some(steps_val) = steps {
                    if let Ok(seq) = serde_json::from_value::<ActionSequence>(steps_val.clone()) {
                        recipes.correct(goal, seq);
                        bus.publish(
                            "computeruse.recipe_learned",
                            serde_json::json!({
                                "goal": goal,
                                "source": "user_correction",
                                "timestamp": aura_bus::protocol::now_secs(),
                            }),
                        );
                        log::info!("[computer-use] Stored user correction for '{}'", goal);
                    } else {
                        log::warn!("[computer-use] Invalid sequence in correct request");
                    }
                } else {
                    log::warn!("[computer-use] Correct request missing steps");
                }
            }
        }

        _ => {}
    }
}

/// Run a sequence, attempt fallback on failure, and learn if successful.
fn run_sequence(
    goal: &str,
    seq: &ActionSequence,
    screen: &mut ScreenModelEngine,
    bus: &mut OptionalBusClient,
    recipes: &mut RecipeStore,
) -> aura_computer_use::ExecutionResult {
    let result = execute_sequence(seq, bus, screen);

    if result.success {
        log::info!("[computer-use] Goal '{}' succeeded", goal);
        recipes.learn(goal, seq.clone());
        bus.publish(
            "computeruse.recipe_learned",
            serde_json::json!({
                "goal": goal,
                "source": "execution_success",
                "timestamp": aura_bus::protocol::now_secs(),
            }),
        );
    } else {
        log::warn!(
            "[computer-use] Goal '{}' failed at step {:?}: {:?}",
            goal,
            result.failed_step,
            result.error
        );

        // Try fallback if available
        if !seq.fallback.is_empty() {
            log::info!("[computer-use] Attempting fallback for '{}'", goal);
            let fallback_seq = ActionSequence {
                goal: format!("{} (fallback)", goal),
                steps: seq.fallback.clone(),
                fallback: Vec::new(),
            };
            let fb_result = execute_sequence(&fallback_seq, bus, screen);
            if fb_result.success {
                log::info!("[computer-use] Fallback succeeded for '{}'", goal);
                recipes.learn(goal, seq.clone());
                bus.publish(
                    "computeruse.recipe_learned",
                    serde_json::json!({
                        "goal": goal,
                        "source": "fallback_success",
                        "timestamp": aura_bus::protocol::now_secs(),
                    }),
                );
                return aura_computer_use::ExecutionResult {
                    success: true,
                    completed_steps: fb_result.completed_steps,
                    failed_step: None,
                    error: None,
                };
            }
            return aura_computer_use::ExecutionResult {
                success: false,
                completed_steps: result.completed_steps,
                failed_step: result.failed_step,
                error: Some(format!(
                    "Primary failed: {}. Fallback also failed.",
                    result.error.unwrap_or_default()
                )),
            };
        }
    }

    result
}
