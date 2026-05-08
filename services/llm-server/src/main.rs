use aura_llm::backend::{InferenceRequest, InferenceResponse, ServerConfig};
use aura_llm::hardware::HardwareInfo;
use aura_llm::model::ModelRegistry;
use log::info;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    info!("AuraOS LLM Server — multi-model, hardware-native inference");

    // Detect hardware
    let hardware = HardwareInfo::detect();
    info!("Hardware: {:?}", hardware);

    // Initialize model registry
    let registry = ModelRegistry::new();
    info!("Model registry: {} models registered", registry.list().len());

    // Recommend model for hardware
    let recommended = registry.recommend(hardware.ram_mb, hardware.vram_mb, true);
    if let Some(model) = recommended {
        info!("Recommended model: {} ({}MB)", model.name, model.estimated_size_mb());
    }

    // Env var configuration
    let mut config = ServerConfig::default();
    config.host = std::env::var("AURA_LLM_HOST").unwrap_or_else(|_| config.host);
    config.port = std::env::var("AURA_LLM_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(config.port);
    if let Ok(path) = std::env::var("AURA_LLM_MODEL_PATH") {
        config.server_path = path;
    }

    let state = Arc::new(Mutex::new(LlmServerState {
        hardware,
        registry,
        config,
        process: None,
        model_loaded: false,
        current_model: None,
    }));

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Health check loop
    loop {
        thread::sleep(Duration::from_secs(30));
        let Ok(mut s) = state.lock() else {
            log::error!("State mutex poisoned in health check");
            continue;
        };
        if s.model_loaded && !s.is_server_running() {
            log::warn!("LLM server process died, restarting...");
            if let Err(e) = s.restart_server() {
                log::error!("Failed to restart server: {}", e);
            }
        }
    }
}

struct LlmServerState {
    hardware: HardwareInfo,
    registry: ModelRegistry,
    config: ServerConfig,
    process: Option<Child>,
    model_loaded: bool,
    current_model: Option<String>,
}

impl LlmServerState {
    fn load_model(&mut self, model_id: &str) -> Result<(), String> {
        let model = self.registry.get(model_id)
            .ok_or_else(|| format!("Model '{}' not found in registry", model_id))?;

        let model_path = self.registry.local_path(model_id)
            .ok_or_else(|| format!("No local path for model '{}'", model_id))?;

        if !model_path.exists() {
            return Err(format!("Model file not found: {:?}. Run download first.", model_path));
        }

        // Configure server for hardware
        self.config.gpu_layers = self.hardware.recommended_gpu_layers(model.estimated_size_mb());
        self.config.threads = self.hardware.cpu_cores;

        info!("Loading model: {} ({} layers on GPU)", model.name, self.config.gpu_layers);

        self.start_server(&model_path)?;
        self.current_model = Some(model_id.to_string());
        self.model_loaded = true;

        info!("Model {} loaded successfully", model_id);
        Ok(())
    }

    fn start_server(&mut self, model_path: &std::path::Path) -> Result<(), String> {
        self.stop_server();

        if !std::path::Path::new(&self.config.server_path).exists() {
            log::warn!("llama-server binary not found at {}", self.config.server_path);
            return Err(format!("llama-server not found at {}", self.config.server_path));
        }

        let mut args = vec![
            "-m".to_string(), model_path.to_string_lossy().to_string(),
            "--port".to_string(), self.config.port.to_string(),
            "--host".to_string(), self.config.host.clone(),
            "-c".to_string(), self.config.ctx_size.to_string(),
            "-b".to_string(), self.config.batch_size.to_string(),
        ];

        if self.config.gpu_layers > 0 {
            args.push("-ngl".to_string());
            args.push(self.config.gpu_layers.to_string());
        } else {
            args.push("-t".to_string());
            args.push(self.config.threads.to_string());
        }

        info!("Starting llama.cpp server: {} {:?}", self.config.server_path, args);

        let child = Command::new(&self.config.server_path)
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start llama-server: {}", e))?;

        self.process = Some(child);

        // Wait for health endpoint
        let health_url = format!("http://{}:{}/health", self.config.host, self.config.port);
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(120) {
            if let Ok(resp) = reqwest::blocking::get(&health_url) {
                if resp.status().is_success() {
                    info!("llama.cpp server ready at {}", health_url);
                    return Ok(());
                }
            }
            thread::sleep(Duration::from_millis(300));
        }

        self.stop_server();
        Err("llama.cpp server failed to start within 120 seconds".to_string())
    }

    fn stop_server(&mut self) {
        if let Some(mut child) = self.process.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.model_loaded = false;
    }

    fn is_server_running(&self) -> bool {
        self.process.as_ref().map(|p| {
            // check if PID still exists
            std::path::Path::new(&format!("/proc/{}", p.id())).exists()
        }).unwrap_or(false)
    }

    fn restart_server(&mut self) -> Result<(), String> {
        if let Some(ref model_id) = self.current_model.clone() {
            self.load_model(model_id)?;
            Ok(())
        } else {
            Err("No model to restart".to_string())
        }
    }

    fn infer(&self, req: &InferenceRequest) -> Result<InferenceResponse, String> {
        if !self.model_loaded {
            return Err("No model loaded".to_string());
        }

        let url = format!("http://{}:{}/completion", self.config.host, self.config.port);

        let body = serde_json::json!({
            "prompt": req.prompt,
            "n_predict": req.max_tokens,
            "temperature": req.temperature,
            "stop": req.stop_sequences,
            "stream": false,
        });

        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .map_err(|e| e.to_string())?;

        let response = client.post(&url)
            .json(&body)
            .send()
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let json: serde_json::Value = response.json()
            .map_err(|e| format!("JSON parse failed: {}", e))?;

        let text = json.get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let tokens_generated = json.get("tokens_predicted")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        let tokens_per_second = json.get("tokens_per_second")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32;

        Ok(InferenceResponse {
            text,
            tokens_generated,
            tokens_per_second,
        })
    }
}

impl Drop for LlmServerState {
    fn drop(&mut self) {
        self.stop_server();
    }
}

fn subscribe_bus(state: Arc<Mutex<LlmServerState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["llm.*"]});
            let _ = writeln!(&stream, "{}", sub);

            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) {
                            handle_message(&msg, &state);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        Err(_) => info!("Bus not available, running standalone"),
    }
}

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<LlmServerState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    match topic {
        Some("llm.load") => {
            if let Some(model_id) = data.get("model_id").and_then(|v| v.as_str()) {
                let Ok(mut s) = state.lock() else {
                    log::error!("State mutex poisoned handling llm.load");
                    return;
                };
                match s.load_model(model_id) {
                    Ok(()) => {
                        let _ = publish_reply(msg, &serde_json::json!({
                            "success": true,
                            "model_id": model_id,
                        }));
                    }
                    Err(e) => {
                        let _ = publish_reply(msg, &serde_json::json!({
                            "success": false,
                            "error": e,
                        }));
                    }
                }
            }
        }
        Some("llm.unload") => {
            let Ok(mut s) = state.lock() else {
                log::error!("State mutex poisoned handling llm.unload");
                return;
            };
            s.stop_server();
            let _ = publish_reply(msg, &serde_json::json!({"success": true}));
        }
        Some("llm.infer") => {
            let req = InferenceRequest {
                prompt: data.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                max_tokens: data.get("max_tokens").and_then(|v| v.as_u64()).unwrap_or(256) as u32,
                temperature: data.get("temperature").and_then(|v| v.as_f64()).unwrap_or(0.7) as f32,
                stop_sequences: data.get("stop")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default(),
            };

            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling llm.infer");
                return;
            };
            match s.infer(&req) {
                Ok(resp) => {
                    let _ = publish_reply(msg, &serde_json::json!({
                        "success": true,
                        "text": resp.text,
                        "tokens_generated": resp.tokens_generated,
                        "tokens_per_second": resp.tokens_per_second,
                    }));
                }
                Err(e) => {
                    let _ = publish_reply(msg, &serde_json::json!({
                        "success": false,
                        "error": e,
                    }));
                }
            }
        }
        Some("llm.models") => {
            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling llm.models");
                return;
            };
            let models: Vec<serde_json::Value> = s.registry.list().iter().map(|m| {
                serde_json::json!({
                    "id": m.id,
                    "name": m.name,
                    "family": format!("{:?}", m.family),
                    "params_b": m.params_b,
                    "quant": format!("{:?}", m.quant),
                    "size_mb": m.estimated_size_mb(),
                    "downloaded": s.registry.is_downloaded(&m.id),
                })
            }).collect();
            let _ = publish_reply(msg, &serde_json::json!({"models": models}));
        }
        Some("llm.hardware") => {
            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling llm.hardware");
                return;
            };
            let _ = publish_reply(msg, &serde_json::json!({
                "backend": s.hardware.backend.name(),
                "device": s.hardware.device_name,
                "vram_mb": s.hardware.vram_mb,
                "ram_mb": s.hardware.ram_mb,
                "cpu_cores": s.hardware.cpu_cores,
                "os": s.hardware.os,
                "arch": s.hardware.arch,
            }));
        }
        Some("llm.status") => {
            let Ok(s) = state.lock() else {
                log::error!("State mutex poisoned handling llm.status");
                return;
            };
            let _ = publish_reply(msg, &serde_json::json!({
                "running": s.model_loaded,
                "model": s.current_model,
                "port": s.config.port,
            }));
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "llm.reply", "data": data});
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
