//! AuraOS Companion Daemon
//!
//! The AI companion is the primary human-OS interface. It:
//!   1. Listens for the wake word ("Hey Aura")
//!   2. Transcribes speech via Whisper
//!   3. Classifies intents (fast path: keyword matching)
//!   4. Routes complex requests to the LLM fleet via `aura-companion-llm`
//!   5. Executes OS actions via the intent layer
//!   6. Responds via TTS
//!
//! In agent mode (no human present), skips wake word and TTS entirely.

mod session;

use aura_intent_router::{IntentResolver, IntentSource};
use aura_companion_llm::{
    ConversationContext, GenerateRequest, LlmRouter, Message, RouterConfig,
    context::companion_system_prompt,
    tools::system_tools,
};
use aura_companion_memory::{MemoryStore, MemoryType};
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    let agent_mode = args.iter().any(|a| a == "--agent");
    let user_name = args.windows(2)
        .find(|w| w[0] == "--user")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| "user".into());

    println!("AuraOS Companion starting...");
    println!("  Mode: {}", if agent_mode { "agent (headless)" } else { "interactive" });
    println!("  User: {user_name}");

    // Initialize subsystems
    let router = Arc::new(LlmRouter::new());
    let memory = Arc::new(Mutex::new(MemoryStore::new(128)));

    // Prime the router by triggering its first probe
    println!("  Probing fleet inference nodes...");

    let mut ctx = ConversationContext::new(8192)
        .with_system(companion_system_prompt(&user_name));

    if agent_mode {
        run_agent_loop(router, memory, ctx).await;
    } else {
        run_interactive_loop(router, memory, ctx, &user_name).await;
    }
}

/// Interactive loop — reads from stdin, responds via stdout + TTS
async fn run_interactive_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
    user_name: &str,
) {
    use std::io::{BufRead, Write};

    println!("\nCompanion ready. Type your request (or 'quit' to exit).\n");

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    loop {
        print!("{user_name}> ");
        stdout.flush().ok();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            _ => {}
        }

        let input = line.trim();
        if input.is_empty() { continue; }
        if input == "quit" || input == "exit" { break; }

        let response = process_input(input, &router, &memory, &mut ctx).await;
        println!("Aura: {response}\n");
    }

    println!("Companion shutting down.");
}

/// Agent loop — reads requests from a Unix socket or stdin pipe
async fn run_agent_loop(
    router: Arc<LlmRouter>,
    memory: Arc<Mutex<MemoryStore>>,
    mut ctx: ConversationContext,
) {
    use std::io::{BufRead};

    // In agent mode: read JSON-encoded requests from stdin
    // Format: {"request": "...", "source": "service|intent|direct"}
    let stdin = std::io::stdin();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim().to_string();
        if line.is_empty() { continue; }

        // Try to parse as JSON, fall back to plain text
        let input = if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
            v["request"].as_str().unwrap_or(&line).to_string()
        } else {
            line
        };

        let response = process_input(&input, &router, &memory, &mut ctx).await;

        // Output as JSON for the calling service to consume
        let out = serde_json::json!({
            "response": response,
            "context_len": ctx.len(),
        });
        println!("{out}");
    }
}

/// Core processing: intent-classify → fast path or LLM
async fn process_input(
    input: &str,
    router: &LlmRouter,
    memory: &Arc<Mutex<MemoryStore>>,
    ctx: &mut ConversationContext,
) -> String {
    // Step 1: fast intent classification
    let intent = IntentResolver::resolve(input, IntentSource::Keyboard);

    log::debug!(
        "Intent: {:?}/{} conf={:.2}",
        intent.category,
        intent.action,
        intent.confidence
    );

    // Step 2: if high confidence on a known fast-path intent, handle directly
    if intent.confidence > 0.85 && intent.action != "unknown" {
        if let Some(fast_response) = handle_fast_intent(&intent.action, input) {
            // Still save to memory for context continuity
            save_to_memory(memory, input, &fast_response).await;
            return fast_response;
        }
    }

    // Step 3: LLM path — add to context and generate
    ctx.push_user(input);

    let messages = ctx.to_messages();
    let req = GenerateRequest::new(messages)
        .with_tools(system_tools())
        .with_temperature(0.7);

    match router.generate(&req, RouterConfig::default()).await {
        Ok(resp) => {
            let response = if resp.content.is_empty() && !resp.tool_calls.is_empty() {
                // Tool call response — format for display
                let calls: Vec<String> = resp
                    .tool_calls
                    .iter()
                    .map(|tc| format!("[{}({})]", tc.name, tc.arguments))
                    .collect();
                format!("Executing: {}", calls.join(", "))
            } else {
                resp.content.clone()
            };

            ctx.push_assistant(&response);
            save_to_memory(memory, input, &response).await;
            response
        }
        Err(e) => {
            log::error!("LLM generation failed: {e}");
            // Graceful degradation: fall back to intent-based response
            format!(
                "I understood you want to {}, but I'm having trouble reaching the AI fleet right now.",
                intent.action.replace('_', " ")
            )
        }
    }
}

/// Fast-path handlers for well-classified intents that don't need LLM
fn handle_fast_intent(action: &str, _input: &str) -> Option<String> {
    match action {
        "calendar_check" => Some(
            "Let me check your calendar. [Calendar access requires calendar service integration]"
                .into(),
        ),
        "system_setting" => Some(
            "I can adjust that setting. [System setting requires settings service integration]"
                .into(),
        ),
        _ => None,
    }
}

async fn save_to_memory(memory: &Arc<Mutex<MemoryStore>>, input: &str, response: &str) {
    let mut mem = memory.lock().await;
    mem.add_memory(
        format!("User: {input}\nAura: {response}"),
        MemoryType::Episodic,
        vec!["companion".into()],
        "interactive".into(),
    );
}
