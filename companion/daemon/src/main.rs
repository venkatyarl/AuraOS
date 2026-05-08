//! AuraOS Companion Daemon
//!
//! The AI companion is the primary human-OS interface. It:
//!   1. Listens for the wake word ("Hey Aura")
//!   2. Transcribes speech via Whisper
//!   3. Classifies intents (fast path: keyword matching)
//!   4. Routes complex requests to the LLM fleet via `aura-companion-llm`
//!   5. **Executes OS actions via the Action Runtime**
//!   6. Responds via TTS
//!
//! Modes:
//!   --agent          Headless mode (JSON stdin/stdout)
//!   --voice          Voice mode with real microphone + Whisper
//!   --voice-simulate Simulated voice mode (type speech, hear TTS response)
//!   (default)        Interactive text mode

mod session;

use aura_action_runtime::{Action, ActionExecutor, ActionResult};
use aura_bus::client::OptionalBusClient;
use aura_intents::{IntentResolver, IntentSource};
use aura_companion_llm::{
    ConversationContext, GenerateRequest, LlmRouter, RouterConfig,
    context::companion_system_prompt,
    tools::system_tools,
};
use aura_memory::{MemoryStore, MemoryType};
use aura_companion_tts::{EspeakEngine, SpeechPriority, SpeechRequest, TtsEngine, Voice};
use aura_companion_whisper::{WakeWordDetector, WhisperConfig, WhisperService, capture::{AudioCapture, VadConfig}};
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    let agent_mode = args.iter().any(|a| a == "--agent");
    let voice_mode = args.iter().any(|a| a == "--voice");
    let voice_simulate = args.iter().any(|a| a == "--voice-simulate");
    let user_name = args.windows(2)
        .find(|w| w[0] == "--user")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| "user".into());

    println!("AuraOS Companion starting...");
    println!("  Mode: {}", match (agent_mode, voice_mode, voice_simulate) {
        (true, _, _) => "agent (headless)",
        (_, true, _) => "voice (microphone)",
        (_, _, true) => "voice-simulate (text-as-speech)",
        _ => "interactive (text)",
    });
    println!("  User: {user_name}");

    let router = Arc::new(LlmRouter::new());
    let memory = Arc::new(Mutex::new(MemoryStore::new(128)));

    println!("  Probing fleet inference nodes...");

    let ctx = ConversationContext::new(8192)
        .with_system(companion_system_prompt(&user_name));

    // ── Bus integration ────────────────────────────────────────────────────
    let (bus_tx, mut bus_rx) = tokio::sync::mpsc::unbounded_channel::<(String, serde_json::Value)>();
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<(String, serde_json::Value)>();
    let mode_label = if agent_mode { "agent" } else { "interactive" };

    let router_for_bus = router.clone();
    let memory_for_bus = memory.clone();
    let cmd_tx_for_bus = cmd_tx.clone();

    std::thread::spawn(move || {
        let mut bus = OptionalBusClient::connect("aura-companion");
        bus.subscribe("presence.changed");
        bus.subscribe("session.switched");
        bus.subscribe("action.completed");
        bus.subscribe("action.failed");
        bus.subscribe("shell.input");
        bus.publish("companion.ready", serde_json::json!({ "mode": mode_label }));

        loop {
            while let Ok((topic, payload)) = cmd_rx.try_recv() {
                bus.publish(&topic, payload);
            }
            for msg in bus.drain() {
                if let (Some(topic), Some(payload)) = (msg.topic, msg.payload) {
                    bus_tx.send((topic, payload)).ok();
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    tokio::spawn(async move {
        while let Some((topic, payload)) = bus_rx.recv().await {
            match topic.as_str() {
                "presence.changed" => {
                    let to = payload["to"].as_str().unwrap_or("unknown");
                    match to {
                        "away" | "sleeping" => log::info!("[companion] User away — going quiet"),
                        "active" => log::info!("[companion] User returned — ready to help"),
                        _ => {}
                    }
                }
                "session.switched" => {
                    let user = payload["user"].as_str().unwrap_or("unknown");
                    log::info!("[companion] Session switched to '{}'", user);
                }
                "action.completed" => {
                    let msg = payload["message"].as_str().unwrap_or("Done");
                    log::info!("[companion] Action completed: {msg}");
                }
                "action.failed" => {
                    let err = payload["message"].as_str().unwrap_or("Unknown error");
                    log::warn!("[companion] Action failed: {err}");
                }
                "shell.input" => {
                    if let Some(text) = payload["text"].as_str() {
                        log::info!("[companion] Shell input: '{text}'");
                        let _ = cmd_tx_for_bus.send(("companion.listening".to_string(), serde_json::json!({})));

                        let router = router_for_bus.clone();
                        let memory = memory_for_bus.clone();
                        let cmd_tx2 = cmd_tx_for_bus.clone();
                        let text = text.to_string();

                        tokio::spawn(async move {
                            let mut ctx = ConversationContext::new(8192)
                                .with_system(companion_system_prompt("user"));
                            let response = process_input(&text, &router, &memory, &mut ctx, &cmd_tx2).await;
                            let _ = cmd_tx2.send(("companion.response".to_string(), serde_json::json!({ "text": response })));
                            let _ = cmd_tx2.send(("companion.idle".to_string(), serde_json::json!({})));
                        });
                    }
                }
                _ => {}
            }
        }
    });

    if agent_mode {
        run_agent_loop(router, memory, ctx, cmd_tx).await;
    } else if voice_simulate {
        run_voice_simulate_loop(router, memory, ctx, &user_name, cmd_tx).await;
    } else if voice_mode {
        run_voice_loop(router, memory, ctx, &user_name, cmd_tx).await;
    } else {
        run_interactive_loop(router, memory, ctx, &user_name, cmd_tx).await;
    }
}

// ── Interactive loop ─────────────────────────────────────────────────────────
async fn run_interactive_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
    _user_name: &str,
    cmd_tx: std::sync::mpsc::Sender<(String, serde_json::Value)>,
) {
    use std::io::{BufRead, Write};
    println!("\nCompanion ready. Type your request (or 'quit' to exit).\n");
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    loop {
        print!("{_user_name}> ");
        stdout.flush().ok();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            _ => {}
        }
        let input = line.trim();
        if input.is_empty() { continue; }
        if input == "quit" || input == "exit" { break; }

        let response = process_input(input, &router, &memory, &mut ctx, &cmd_tx).await;
        println!("Aura: {response}\n");
    }
    println!("Companion shutting down.");
}

// ── Agent loop ───────────────────────────────────────────────────────────────
async fn run_agent_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
    cmd_tx: std::sync::mpsc::Sender<(String, serde_json::Value)>,
) {
    use std::io::BufRead;
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim().to_string();
        if line.is_empty() { continue; }
        let input = if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
            v["request"].as_str().unwrap_or(&line).to_string()
        } else {
            line
        };
        let response = process_input(&input, &router, &memory, &mut ctx, &cmd_tx).await;
        let out = serde_json::json!({ "response": response, "context_len": ctx.len() });
        println!("{out}");
    }
}

// ── Voice simulate loop ──────────────────────────────────────────────────────
async fn run_voice_simulate_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
    _user_name: &str,
    cmd_tx: std::sync::mpsc::Sender<(String, serde_json::Value)>,
) {
    use std::io::{BufRead, Write};

    let tts = match EspeakEngine::new() {
        Ok(e) => { println!("  TTS: espeak ready"); Some(e) }
        Err(e) => { println!("  TTS: unavailable ({e}), responses will be text-only"); None }
    };

    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║  Voice Simulation Mode                                       ║");
    println!("║  Type what you would say (e.g. 'Hey Aura, what time is it') ║");
    println!("║  Type 'quit' to exit                                         ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let input = line.trim();
        if input.is_empty() { continue; }
        if input == "quit" || input == "exit" { break; }

        let (wake_detected, utterance) = WakeWordDetector::detect(input);
        if !wake_detected {
            println!("  [wake word not detected — try 'Hey Aura, ...']");
            continue;
        }

        print!("\n  🎤 '{utterance}'\n  ");
        stdout.flush().ok();

        let response = process_input(&utterance, &router, &memory, &mut ctx, &cmd_tx).await;

        if let Some(ref engine) = tts {
            let req = SpeechRequest::new(&response, Voice::Default, SpeechPriority::Interrupt);
            if let Err(e) = engine.speak(&req) {
                println!("  [TTS error: {e}]");
            }
        }

        println!("  🔊 Aura: {response}\n");
    }
    println!("Companion shutting down.");
}

// ── Voice loop (real microphone) ─────────────────────────────────────────────
async fn run_voice_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
    _user_name: &str,
    cmd_tx: std::sync::mpsc::Sender<(String, serde_json::Value)>,
) {
    let whisper_config = WhisperConfig::default();
    let whisper = match WhisperService::new(whisper_config) {
        Ok(w) => { println!("  Whisper: transcription ready"); Some(w) }
        Err(e) => { println!("  Whisper: unavailable ({e}), falling back to text"); None }
    };

    let tts = match EspeakEngine::new() {
        Ok(e) => { println!("  TTS: espeak ready"); Some(e) }
        Err(e) => { println!("  TTS: unavailable ({e}), responses will be text-only"); None }
    };

    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║  Voice Mode                                                  ║");
    println!("║  Say 'Hey Aura' followed by your request                     ║");
    println!("║  Press Ctrl+C to exit                                        ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    if whisper.is_none() {
        println!("WARNING: Whisper not available. Install whisper.cpp and a model to /opt/auraos/models/");
        return;
    }

    let voice_dir = std::path::PathBuf::from("/tmp/aura-voice");
    std::fs::create_dir_all(&voice_dir).ok();

    let mut capture: Option<AudioCapture> = None;
    match AudioCapture::new(VadConfig::default()) {
        Ok(mut c) => {
            if let Err(e) = c.start() {
                println!("  Microphone: failed to start ({e}), using file polling");
            } else {
                println!("  Microphone: listening...");
                capture = Some(c);
            }
        }
        Err(e) => {
            println!("  Microphone: not available ({e}), using file polling");
        }
    }

    let mut file_seen = std::collections::HashSet::new();
    let mut utterance_counter = 0u64;

    loop {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        if let Some(ref cap) = capture {
            if let Some(samples) = cap.take_utterance() {
                utterance_counter += 1;
                let wav_path = voice_dir.join(format!("utterance_{utterance_counter:04}.wav"));
                if let Err(e) = cap.save_wav(&samples, &wav_path) {
                    println!("  [WAV save failed: {e}]");
                    continue;
                }
                process_utterance(&wav_path, whisper.as_ref().unwrap(), &router, &memory, &mut ctx, &cmd_tx, tts.as_ref()).await;
            }
        }

        let entries: Vec<_> = std::fs::read_dir(&voice_dir)
            .into_iter().flatten().flatten()
            .filter_map(|e| {
                let path = e.path();
                if path.extension()?.to_str()? == "wav" { Some(path) } else { None }
            })
            .collect();

        for path in entries {
            let id = path.display().to_string();
            if file_seen.contains(&id) { continue; }
            file_seen.insert(id);
            process_utterance(&path, whisper.as_ref().unwrap(), &router, &memory, &mut ctx, &cmd_tx, tts.as_ref()).await;
        }
    }
}

async fn process_utterance(
    wav_path: &std::path::Path,
    whisper: &WhisperService,
    router: &Arc<LlmRouter>,
    memory: &Arc<Mutex<MemoryStore>>,
    ctx: &mut ConversationContext,
    cmd_tx: &std::sync::mpsc::Sender<(String, serde_json::Value)>,
    tts: Option<&EspeakEngine>,
) {
    println!("  🎤 Processing audio: {}", wav_path.display());

    let transcript = match whisper.transcribe_file(wav_path) {
        Ok(t) => t,
        Err(e) => { println!("  [Transcription failed: {e}]"); return; }
    };

    if transcript.is_empty() { println!("  [No speech detected]"); return; }
    if !transcript.wake_word_triggered {
        println!("  [Wake word not detected: '{}']", transcript.text);
        return;
    }

    println!("  🎯 '{}' → processing", transcript.text);
    let response = process_input(&transcript.text, router, memory, ctx, cmd_tx).await;

    if let Some(engine) = tts {
        let req = SpeechRequest::new(&response, Voice::Default, SpeechPriority::Interrupt);
        let _ = engine.speak(&req);
    }

    println!("  🔊 Aura: {response}\n");
}

// ── Core processing ──────────────────────────────────────────────────────────
async fn process_input(
    input: &str,
    router: &LlmRouter,
    memory: &Arc<Mutex<MemoryStore>>,
    ctx: &mut ConversationContext,
    cmd_tx: &std::sync::mpsc::Sender<(String, serde_json::Value)>,
) -> String {
    let intent = IntentResolver::resolve(input, IntentSource::Voice);

    log::debug!("Intent: {:?}/{} conf={:.2}", intent.category, intent.action, intent.confidence);

    if intent.confidence > 0.85 && intent.action != "unknown" {
        if let Some(result) = handle_fast_intent(&intent.action, input, cmd_tx) {
            let msg = if result.success { result.message } else { format!("I tried, but: {}", result.message) };
            save_to_memory(memory, input, &msg).await;
            return msg;
        }
    }

    ctx.push_user(input);
    let messages = ctx.to_messages();
    let req = GenerateRequest::new(messages)
        .with_tools(system_tools())
        .with_temperature(0.7);

    match router.generate(&req, RouterConfig::default()).await {
        Ok(resp) => {
            let response = if resp.content.is_empty() && !resp.tool_calls.is_empty() {
                let mut results = Vec::new();
                for tc in &resp.tool_calls {
                    if let Some(action) = parse_tool_call_as_action(&tc.name, &tc.arguments) {
                        let result = ActionExecutor::execute(&action);
                        let _ = cmd_tx.send(("action.execute".to_string(), serde_json::to_value(&action).unwrap_or_default()));
                        results.push(format!("[{}: {}]", tc.name, result.message));
                    } else {
                        results.push(format!("[{}: tool not mapped]", tc.name));
                    }
                }
                format!("Executing: {}", results.join(", "))
            } else {
                resp.content.clone()
            };

            ctx.push_assistant(&response);
            save_to_memory(memory, input, &response).await;
            response
        }
        Err(e) => {
            log::error!("LLM generation failed: {e}");
            format!("I understood you want to {}, but I'm having trouble reaching the AI fleet right now.", intent.action.replace('_', " "))
        }
    }
}

// ── Fast intent handler — covers all AuraOS system controls ──────────────────
fn handle_fast_intent(
    action: &str,
    input: &str,
    cmd_tx: &std::sync::mpsc::Sender<(String, serde_json::Value)>,
) -> Option<ActionResult> {
    use aura_action_runtime::Action;

    let act: Action = match action {
        // ── App launching ─────────────────────────────────────────────────────
        "open_terminal" | "launch_terminal" => Action::OpenApp { app_id: "terminal".into() },
        "open_files" | "open_file_manager" | "show_files" => Action::OpenApp { app_id: "files".into() },
        "open_settings" | "open_preferences" | "show_settings" => Action::OpenApp { app_id: "settings".into() },
        "open_browser" | "open_web" | "launch_browser" => Action::OpenApp { app_id: "browser".into() },
        "open_calculator" => Action::OpenApp { app_id: "calculator".into() },
        "open_calendar" | "show_calendar" | "check_calendar" => Action::OpenApp { app_id: "calendar".into() },
        "open_app" => {
            return Some(ActionResult::err("I need to know which app to open. Try 'Hey Aura, open terminal'."));
        }

        // ── Display ───────────────────────────────────────────────────────────
        "set_brightness" | "adjust_brightness" | "change_brightness" | "dim_screen" | "brighten_screen" => {
            let percent = extract_number(input).unwrap_or(50);
            Action::SetSetting { domain: "display".into(), key: "brightness".into(), value: format!("{percent}%") }
        }
        "set_night_mode" | "toggle_night_mode" | "toggle_night_light" | "enable_night_light" | "disable_night_light" => {
            let enable = !input.to_lowercase().contains("off") && !input.to_lowercase().contains("disable");
            Action::SetSetting { domain: "display".into(), key: "night_mode".into(), value: enable.to_string() }
        }

        // ── Audio ─────────────────────────────────────────────────────────────
        "set_volume" | "adjust_volume" | "change_volume" | "turn_up_volume" | "turn_down_volume" | "mute" | "unmute" => {
            if input.to_lowercase().contains("mute") && !input.to_lowercase().contains("unmute") {
                Action::SetSetting { domain: "audio".into(), key: "mute".into(), value: "true".into() }
            } else if input.to_lowercase().contains("unmute") {
                Action::SetSetting { domain: "audio".into(), key: "mute".into(), value: "false".into() }
            } else {
                let percent = extract_number(input).unwrap_or(50);
                Action::SetSetting { domain: "audio".into(), key: "volume".into(), value: format!("{percent}%") }
            }
        }

        // ── Network ───────────────────────────────────────────────────────────
        "connect_wifi" | "wifi_connect" => {
            let ssid = extract_quoted_or_word_after(input, "to").unwrap_or_else(|| input.to_string());
            Action::SetSetting { domain: "network".into(), key: "wifi".into(), value: ssid }
        }
        "disconnect_wifi" | "wifi_disconnect" | "turn_off_wifi" => {
            Action::SetSetting { domain: "network".into(), key: "wifi".into(), value: "off".into() }
        }
        "scan_wifi" | "wifi_scan" | "find_networks" => {
            Action::BusMessage { topic: "network.wifi.scan".into(), payload: serde_json::Value::Null }
        }

        // ── Bluetooth ─────────────────────────────────────────────────────────
        "bluetooth_scan" | "scan_bluetooth" | "find_bluetooth_devices" => {
            Action::BusMessage { topic: "bluetooth.scan".into(), payload: serde_json::Value::Null }
        }
        "bluetooth_connect" | "connect_bluetooth" => {
            Action::BusMessage { topic: "bluetooth.connect".into(), payload: serde_json::json!({ "mac": extract_mac_or_name(input).unwrap_or_default() }) }
        }
        "bluetooth_disconnect" | "disconnect_bluetooth" => {
            Action::BusMessage { topic: "bluetooth.disconnect".into(), payload: serde_json::json!({ "mac": extract_mac_or_name(input).unwrap_or_default() }) }
        }

        // ── Notifications ─────────────────────────────────────────────────────
        "show_notification" | "send_notification" | "notify" => {
            Action::BusMessage { topic: "notification.show".into(), payload: serde_json::json!({
                "app_id": "companion",
                "title": "Aura",
                "body": input,
                "urgency": "normal"
            })}
        }
        "clear_notifications" | "dismiss_notifications" => {
            Action::BusMessage { topic: "notification.dismiss_all".into(), payload: serde_json::Value::Null }
        }
        "do_not_disturb" | "enable_dnd" | "disable_dnd" => {
            let enable = !input.to_lowercase().contains("off") && !input.to_lowercase().contains("disable");
            Action::SetSetting { domain: "settings".into(), key: "aura.notifications.do_not_disturb".into(), value: enable.to_string() }
        }

        // ── Power ─────────────────────────────────────────────────────────────
        "query_battery" | "battery_level" | "how_much_battery" => {
            Action::QueryState { key: "battery".into() }
        }
        "set_power_profile" | "change_power_profile" => {
            let profile = if input.to_lowercase().contains("performance") { "performance" }
                else if input.to_lowercase().contains("save") || input.to_lowercase().contains("battery") { "powersave" }
                else if input.to_lowercase().contains("silent") { "silent" }
                else { "balanced" };
            Action::SetSetting { domain: "power".into(), key: "profile".into(), value: profile.into() }
        }

        // ── Clipboard ─────────────────────────────────────────────────────────
        "copy_to_clipboard" | "clipboard_copy" => {
            Action::SetSetting { domain: "clipboard".into(), key: "set".into(), value: input.into() }
        }

        // ── Idle / Screen ─────────────────────────────────────────────────────
        "lock_screen" | "screen_lock" => {
            Action::BusMessage { topic: "session.lock".into(), payload: serde_json::Value::Null }
        }
        "configure_idle" | "set_idle_timeout" => {
            let secs = extract_number(input).map(|n| n as u64 * 60).unwrap_or(300);
            Action::SetSetting { domain: "idle".into(), key: "lock_timeout".into(), value: secs.to_string() }
        }

        // ── System queries ────────────────────────────────────────────────────
        "query_time" | "what_time" | "what_time_is_it" | "current_time" => {
            Action::QueryState { key: "time".into() }
        }
        "query_date" | "what_day" | "what_date" | "today" => {
            Action::QueryState { key: "date".into() }
        }
        "query_uptime" | "how_long_running" => {
            Action::QueryState { key: "uptime".into() }
        }
        "query_thermal" | "how_hot" | "temperature" => {
            Action::QueryState { key: "thermal".into() }
        }
        "query_wifi" | "wifi_status" | "network_status" => {
            Action::QueryState { key: "wifi".into() }
        }
        "query_display" | "display_status" => {
            Action::QueryState { key: "display".into() }
        }
        "query_audio" | "audio_status" | "volume_status" => {
            Action::QueryState { key: "audio".into() }
        }
        "query_bluetooth" | "bluetooth_status" => {
            Action::QueryState { key: "bluetooth".into() }
        }
        "query_notifications" | "notification_status" => {
            Action::QueryState { key: "notifications".into() }
        }
        "query_clipboard" | "clipboard_status" => {
            Action::QueryState { key: "clipboard".into() }
        }
        "query_power" | "power_status" | "check_power" => {
            Action::QueryState { key: "power".into() }
        }
        "query_usb" | "usb_devices" | "list_usb" => {
            Action::QueryState { key: "usb".into() }
        }
        "query_bundles" | "installed_apps" | "list_apps" | "what_apps" => {
            Action::QueryState { key: "bundles".into() }
        }
        "query_updates" | "check_updates" | "update_status" => {
            Action::QueryState { key: "update".into() }
        }
        "query_llm" | "ai_status" | "model_status" | "which_model" => {
            Action::QueryState { key: "llm".into() }
        }
        "query_presence" | "user_status" => {
            Action::QueryState { key: "presence".into() }
        }
        "query_time_sync" | "ntp_status" | "time_sync" => {
            Action::QueryState { key: "time_sync".into() }
        }

        // ── USB ───────────────────────────────────────────────────────────────
        "eject_usb" | "safely_remove" | "unmount_drive" => {
            let device = extract_quoted_or_word_after(input, "eject")
                .or_else(|| extract_quoted_or_word_after(input, "remove"))
                .unwrap_or_else(|| input.to_string());
            Action::SetSetting { domain: "usb".into(), key: "eject".into(), value: device }
        }

        // ── Updates ───────────────────────────────────────────────────────────
        "apply_updates" | "install_updates" | "update_now" => {
            Action::SetSetting { domain: "update".into(), key: "apply".into(), value: "true".into() }
        }
        "switch_channel" | "change_channel" => {
            let channel = if input.contains("stable") { "stable" }
                else if input.contains("beta") { "beta" }
                else if input.contains("nightly") { "nightly" }
                else { "stable" };
            Action::SetSetting { domain: "update".into(), key: "channel".into(), value: channel.into() }
        }

        // ── Bundle manager ────────────────────────────────────────────────────
        "install_app" | "install_bundle" => {
            let path = extract_quoted_or_word_after(input, "install")
                .unwrap_or_else(|| input.to_string());
            Action::SetSetting { domain: "bundle".into(), key: "install".into(), value: path }
        }
        "uninstall_app" | "remove_app" | "delete_app" => {
            let id = extract_quoted_or_word_after(input, "uninstall")
                .or_else(|| extract_quoted_or_word_after(input, "remove"))
                .unwrap_or_else(|| input.to_string());
            Action::SetSetting { domain: "bundle".into(), key: "uninstall".into(), value: id }
        }

        // ── LLM model control ─────────────────────────────────────────────────
        "load_model" | "switch_model" | "use_model" => {
            let model = extract_quoted_or_word_after(input, "model")
                .or_else(|| extract_quoted_or_word_after(input, "load"))
                .or_else(|| extract_quoted_or_word_after(input, "use"))
                .unwrap_or_else(|| input.to_string());
            Action::SetSetting { domain: "llm".into(), key: "load".into(), value: model }
        }
        "unload_model" | "stop_model" => {
            Action::SetSetting { domain: "llm".into(), key: "unload".into(), value: "true".into() }
        }

        // ── URL / Path ────────────────────────────────────────────────────────
        "open_url" | "visit_website" | "go_to" => {
            if let Some(url) = extract_url(input) { Action::OpenUrl { url } }
            else { return Some(ActionResult::err("I couldn't find a URL in that request.")); }
        }

        _ => return None,
    };

    let result = ActionExecutor::execute(&act);
    let _ = cmd_tx.send(("action.execute".to_string(), serde_json::to_value(&act).unwrap_or_default()));
    Some(result)
}

fn parse_tool_call_as_action(name: &str, args: &serde_json::Value) -> Option<Action> {
    let v = args;
    match name {
        "open_app" | "open_surface" => Some(Action::OpenApp { app_id: v["app_id"].as_str().unwrap_or_default().into() }),
        "run_command" => Some(Action::RunCommand {
            command: v["command"].as_str().unwrap_or_default().into(),
            args: v["args"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
        }),
        "set_setting" => Some(Action::SetSetting {
            domain: v["domain"].as_str().unwrap_or_default().into(),
            key: v["key"].as_str().unwrap_or_default().into(),
            value: v["value"].as_str().unwrap_or_default().into(),
        }),
        "system_setting" => {
            let setting = v["setting"].as_str().unwrap_or_default();
            let parts: Vec<&str> = setting.split('.').collect();
            if parts.len() >= 2 {
                let domain = parts[0];
                let key = parts[1];
                let value = v["value"].as_str().unwrap_or_default();
                Some(Action::SetSetting { domain: domain.into(), key: key.into(), value: value.into() })
            } else {
                None
            }
        },
        "query_state" => Some(Action::QueryState { key: v["key"].as_str().unwrap_or_default().into() }),
        "open_url" => Some(Action::OpenUrl { url: v["url"].as_str().unwrap_or_default().into() }),
        "send_message" => Some(Action::BusMessage {
            topic: "message.send".into(),
            payload: serde_json::json!({ "to": v["to"].as_str(), "body": v["body"].as_str(), "channel": v["channel"].as_str() }),
        }),
        "set_reminder" => Some(Action::BusMessage {
            topic: "reminder.set".into(),
            payload: serde_json::json!({ "text": v["text"].as_str(), "when": v["when"].as_str() }),
        }),
        "execute_intent" => Some(Action::BusMessage {
            topic: "intent.execute".into(),
            payload: serde_json::json!({ "intent": v["intent"].as_str(), "params": v["params"].as_str() }),
        }),
        "query_fabric" => Some(Action::BusMessage {
            topic: "fabric.query".into(),
            payload: serde_json::json!({ "bundle_id": v["bundle_id"].as_str(), "method": v["method"].as_str(), "payload": v["payload"].as_str() }),
        }),
        _ => None,
    }
}

// ── Extraction helpers ───────────────────────────────────────────────────────

fn extract_number(text: &str) -> Option<u8> {
    text.split_whitespace()
        .filter_map(|w| w.trim_end_matches('%').parse::<u8>().ok())
        .next()
}

fn extract_url(text: &str) -> Option<String> {
    for word in text.split_whitespace() {
        let w = word.trim_end_matches(|c| c == '.' || c == ',' || c == '!' || c == '?');
        if w.starts_with("http://") || w.starts_with("https://") { return Some(w.to_string()); }
        if w.contains('.') && !w.starts_with('.') && !w.ends_with('.') { return Some(format!("https://{w}")); }
    }
    None
}

fn extract_quoted_or_word_after(text: &str, after: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if let Some(pos) = lower.find(&format!(" {after} ")) {
        let rest = &text[pos + after.len() + 2..];
        return Some(rest.trim().trim_matches('"').to_string());
    }
    None
}

fn extract_mac_or_name(text: &str) -> Option<String> {
    // Look for MAC address pattern or quoted device name
    for word in text.split_whitespace() {
        if word.contains(':') && word.len() == 17 { return Some(word.to_string()); }
    }
    extract_quoted_or_word_after(text, "to")
}

async fn save_to_memory(memory: &Arc<Mutex<MemoryStore>>, input: &str, response: &str) {
    let mut mem = memory.lock().await;
    mem.add_memory(format!("User: {input}\nAura: {response}"), MemoryType::Episodic, vec!["companion".into()], "interactive".into());
}
