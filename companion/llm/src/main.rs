//! AuraOS LLM Companion Daemon
//!
//! Connects to aura-bus, handles llm.* topics, and forwards prompts
//! to a local llama.cpp server via HTTP.

use aura_bus::client::OptionalBusClient;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("aura-llm starting...");

    let host = std::env::var("AURA_LLM_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("AURA_LLM_PORT").unwrap_or_else(|_| "8080".to_string());
    let model_path = std::env::var("AURA_LLM_MODEL_PATH").ok();
    let url = format!("http://{}:{}/completion", host, port);

    let mut bus = OptionalBusClient::connect("aura-llm");
    bus.subscribe("llm.prompt");
    bus.subscribe("llm.load_model");
    bus.subscribe("llm.unload_model");
    bus.subscribe("llm.clear_context");

    let (result_tx, result_rx) = channel::<(String, serde_json::Value)>();
    let mut child_process: Option<std::process::Child> = None;
    let mut mock_mode = !is_server_running(&host, &port);

    if mock_mode {
        log::warn!("llama-server not running — mock mode enabled");
    } else {
        log::info!("Connected to llama-server at {}:{}", host, port);
    }

    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("aura-llm: SIGTERM received, shutting down");
            break;
        }

        for msg in bus.drain() {
            let topic = msg.topic.as_deref().unwrap_or("");
            let payload = msg.payload.unwrap_or(serde_json::Value::Null);

            match topic {
                "llm.prompt" => {
                    let prompt = payload
                        .get("prompt")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    bus.publish("llm.thinking", serde_json::json!({ "prompt": &prompt }));

                    let url = url.clone();
                    let tx = result_tx.clone();
                    let is_mock = mock_mode;
                    thread::spawn(move || {
                        let result = if is_mock {
                            Ok(format!("[mock] {}", prompt))
                        } else {
                            query_llama(&url, &prompt)
                        };
                        match result {
                            Ok(text) => {
                                let _ = tx.send((
                                    "llm.response".to_string(),
                                    serde_json::json!({ "text": text }),
                                ));
                            }
                            Err(e) => {
                                let _ = tx.send((
                                    "llm.error".to_string(),
                                    serde_json::json!({ "error": e.to_string() }),
                                ));
                            }
                        }
                    });
                }
                "llm.load_model" => {
                    if mock_mode {
                        if let Some(ref path) = model_path {
                            log::info!("Attempting to start llama-server with model {}", path);
                            match std::process::Command::new("llama-server")
                                .args(["-m", path, "--host", &host, "--port", &port])
                                .spawn()
                            {
                                Ok(child) => {
                                    child_process = Some(child);
                                    thread::sleep(Duration::from_secs(3));
                                    if is_server_running(&host, &port) {
                                        mock_mode = false;
                                        bus.publish(
                                            "llm.model_loaded",
                                            serde_json::json!({ "model": path }),
                                        );
                                    } else {
                                        bus.publish(
                                            "llm.error",
                                            serde_json::json!({ "error": "llama-server started but not responding" }),
                                        );
                                    }
                                }
                                Err(e) => {
                                    bus.publish(
                                        "llm.error",
                                        serde_json::json!({ "error": format!("Failed to spawn llama-server: {}", e) }),
                                    );
                                }
                            }
                        } else {
                            bus.publish(
                                "llm.error",
                                serde_json::json!({ "error": "No AURA_LLM_MODEL_PATH set" }),
                            );
                        }
                    } else {
                        bus.publish(
                            "llm.model_loaded",
                            serde_json::json!({ "model": model_path.as_deref().unwrap_or("") }),
                        );
                    }
                }
                "llm.unload_model" => {
                    if let Some(mut child) = child_process.take() {
                        let _ = child.kill();
                    }
                    mock_mode = true;
                    bus.publish("llm.model_unloaded", serde_json::json!({}));
                }
                "llm.clear_context" => {
                    bus.publish("llm.response", serde_json::json!({ "cleared": true }));
                }
                _ => {}
            }
        }

        while let Ok((topic, payload)) = result_rx.try_recv() {
            bus.publish(&topic, payload);
        }

        thread::sleep(Duration::from_millis(50));
    }

    if let Some(mut child) = child_process.take() {
        let _ = child.kill();
    }
    log::info!("aura-llm exited");
}

fn is_server_running(host: &str, port: &str) -> bool {
    let url = format!("http://{}:{}/health", host, port);
    reqwest::blocking::get(&url).is_ok()
}

fn query_llama(url: &str, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let body = serde_json::json!({
        "prompt": prompt,
        "n_predict": 256,
        "temperature": 0.7,
        "stream": false,
    });
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    let resp = client.post(url).json(&body).send()?;
    let json: serde_json::Value = resp.json()?;
    Ok(json
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string())
}
