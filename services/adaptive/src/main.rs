//! AuraOS Adaptive Intelligence Service
//!
//! Connects to the Aura bus, learns user behavior patterns from context events,
//! and proactively suggests actions, auto-tunes parameters, detects focus, and
//! pre-warms likely-next applications.

use aura_adaptive::{
    AutoTuner, BehaviorEngine, FocusDetector, PredictiveLauncher, SuggestionEngine, UserContext,
    now_secs, patterns_path,
};
use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::{BusMsg, BusOp};
use std::time::{Duration, Instant};

const LOOP_INTERVAL: Duration = Duration::from_millis(100);
const SUGGESTION_INTERVAL: Duration = Duration::from_secs(300); // 5 minutes
const PERSIST_INTERVAL: Duration = Duration::from_secs(60);

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    println!("AuraOS Adaptive Intelligence starting...");

    let patterns_file = patterns_path();
    let mut engine = BehaviorEngine::load(&patterns_file);
    let mut suggestion_engine = SuggestionEngine::new();
    let mut auto_tuner = AutoTuner::new();
    let mut focus_detector = FocusDetector::new();

    let mut bus = OptionalBusClient::connect("aura-adaptive");
    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available (will retry)");
    }

    let topics = [
        "context.changed",
        "adaptive.suggestion_accepted",
        "adaptive.suggestion_rejected",
        "adaptive.patterns",
        "adaptive.reset",
    ];
    for topic in &topics {
        bus.subscribe(topic);
    }

    println!("  Patterns loaded: {} apps", engine.patterns().app_usage.len());
    println!("  Auto-tune: {}", if auto_tuner.is_enabled() { "enabled" } else { "disabled" });
    println!("  Ready. Learning and adapting...\n");

    let mut last_suggestion_check = Instant::now();
    let mut last_persist = Instant::now();
    let mut current_context: Option<UserContext> = None;

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-adaptive] SIGTERM received — saving patterns and shutting down");
            engine.save(&patterns_file);
            break;
        }

        // Drain all pending bus messages
        for msg in bus.drain() {
            handle_message(
                &msg,
                &mut bus,
                &mut engine,
                &mut suggestion_engine,
                &mut auto_tuner,
                &mut focus_detector,
                &mut current_context,
            );
        }

        // Periodic suggestion evaluation
        if last_suggestion_check.elapsed() >= SUGGESTION_INTERVAL {
            if let Some(ref ctx) = current_context {
                evaluate_suggestions(ctx, &mut engine, &mut suggestion_engine, &mut bus);
                evaluate_auto_tuner(ctx, &mut auto_tuner, &mut engine, &mut bus);
                evaluate_predictive_launcher(ctx, &engine, &mut bus);
            }
            last_suggestion_check = Instant::now();
        }

        // Periodic persistence
        if last_persist.elapsed() >= PERSIST_INTERVAL {
            engine.save(&patterns_file);
            last_persist = Instant::now();
        }

        std::thread::sleep(LOOP_INTERVAL);
    }
}

fn handle_message(
    msg: &BusMsg,
    bus: &mut OptionalBusClient,
    engine: &mut BehaviorEngine,
    _suggestion_engine: &mut SuggestionEngine,
    _auto_tuner: &mut AutoTuner,
    focus_detector: &mut FocusDetector,
    current_context: &mut Option<UserContext>,
) {
    match msg.op {
        BusOp::Event | BusOp::Req => {
            if let Some(topic) = msg.topic.as_deref() {
                match topic {
                    "context.changed" => {
                        if let Some(ref payload) = msg.payload {
                            let ctx = UserContext::from_json(payload);
                            *current_context = Some(ctx.clone());

                            // Learn from context
                            engine.observe_context(&ctx);

                            // Focus detection
                            let ts = now_secs();
                            if let Some(change) = focus_detector.update(&ctx, ts) {
                                bus.publish(
                                    "adaptive.focus_changed",
                                    serde_json::json!({
                                        "state": change.state.to_string(),
                                        "previous_state": change.previous_state.to_string(),
                                        "duration_secs": change.duration_secs,
                                        "app": change.app,
                                    }),
                                );

                                // Suggest break after 45 min focused
                                if change.state == aura_adaptive::FocusState::Focused
                                    && change.duration_secs >= 45 * 60
                                {
                                    let suggestion_id = format!("sugg-break-{}", ts);
                                    bus.publish(
                                        "adaptive.suggestion",
                                        serde_json::json!({
                                            "id": suggestion_id,
                                            "category": "break",
                                            "confidence": 0.9,
                                            "action": {
                                                "type": "notifications.show",
                                                "title": "Take a break",
                                                "body": "You've been focused for 45 minutes. Consider a short break.",
                                            },
                                            "reason": "You've been focused for 45 minutes",
                                            "timestamp": ts,
                                        }),
                                    );
                                }
                            }

                            // Camera focus stub (just log if enabled)
                            if aura_adaptive::FocusDetector::camera_focus_enabled() {
                                log::debug!("[adaptive] Camera focus detection enabled (stub — no CV implementation)");
                            }
                        }
                    }

                    "adaptive.suggestion_accepted" => {
                        if let Some(ref payload) = msg.payload {
                            let category = payload
                                .get("category")
                                .and_then(|v| v.as_str())
                                .unwrap_or("unknown");
                            engine.boost_pattern(category, payload);
                            log::info!("[adaptive] Suggestion accepted for '{}' — boosting confidence", category);
                        }
                    }

                    "adaptive.suggestion_rejected" => {
                        if let Some(ref payload) = msg.payload {
                            let category = payload
                                .get("category")
                                .and_then(|v| v.as_str())
                                .unwrap_or("unknown");
                            engine.reduce_pattern(category, payload, 3600); // 1 hour cooldown
                            log::info!("[adaptive] Suggestion rejected for '{}' — reducing confidence + cooldown", category);
                        }
                    }

                    "adaptive.patterns" => {
                        if let Some(ref id) = msg.id {
                            let payload = serde_json::to_value(engine.patterns()).unwrap_or_default();
                            bus.reply_ok(id, payload);
                        }
                    }

                    "adaptive.reset" => {
                        if let Some(ref id) = msg.id {
                            engine.clear_patterns();
                            engine.save(&patterns_path());
                            bus.reply_ok(id, serde_json::json!({"ok": true}));
                            log::info!("[adaptive] Patterns reset by request");
                        }
                    }

                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn evaluate_suggestions(
    ctx: &UserContext,
    engine: &mut BehaviorEngine,
    suggestion_engine: &mut SuggestionEngine,
    bus: &mut OptionalBusClient,
) {
    let suggestions = suggestion_engine.evaluate(ctx, engine);
    for sugg in suggestions {
        let topic = "adaptive.suggestion";
        let payload = serde_json::to_value(&sugg).unwrap_or_default();
        bus.publish(topic, payload);
        log::info!(
            "[adaptive] Suggestion: {} (confidence={:.2})",
            sugg.category,
            sugg.confidence
        );
    }
}

fn evaluate_auto_tuner(
    ctx: &UserContext,
    auto_tuner: &mut AutoTuner,
    engine: &mut BehaviorEngine,
    bus: &mut OptionalBusClient,
) {
    let actions = auto_tuner.evaluate(ctx, engine);
    for action in actions {
        bus.publish(action.topic, action.payload.clone());
        bus.publish(
            "adaptive.auto_tuned",
            serde_json::json!({
                "topic": action.topic,
                "payload": action.payload,
                "description": action.description,
                "timestamp": now_secs(),
            }),
        );
        log::info!("[adaptive] Auto-tuned: {}", action.description);
    }
}

fn evaluate_predictive_launcher(
    ctx: &UserContext,
    engine: &BehaviorEngine,
    bus: &mut OptionalBusClient,
) {
    if let Some((app, confidence)) = PredictiveLauncher::evaluate(ctx, engine) {
        bus.publish(
            "app.prewarm",
            serde_json::json!({
                "app": app,
                "confidence": confidence,
                "reason": "predictive",
            }),
        );
        log::info!("[adaptive] Pre-warming app '{}' (confidence={:.2})", app, confidence);
    }
}
