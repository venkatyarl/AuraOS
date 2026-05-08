//! LLM backend abstraction
//!
//! Defines the interface for LLM inference backends.
//! Actual implementations (llama.cpp server, candle, etc.) live in the server service.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRequest {
    pub prompt: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub stop_sequences: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResponse {
    pub text: String,
    pub tokens_generated: u32,
    pub tokens_per_second: f32,
}

/// Abstract LLM backend trait
/// Implementations handle model loading and inference
pub trait LlmBackend: Send + Sync {
    fn name(&self) -> &'static str;
    fn load_model(&mut self, model_path: &std::path::Path) -> Result<(), String>;
    fn infer(&self, req: &InferenceRequest) -> Result<InferenceResponse, String>;
    fn is_running(&self) -> bool;
    fn shutdown(&mut self);
}

/// Server configuration for launching llama.cpp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub server_path: String,
    pub port: u16,
    pub host: String,
    pub gpu_layers: u32,
    pub ctx_size: u32,
    pub threads: usize,
    pub batch_size: u32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            server_path: "/opt/auraos/bin/llama-server".to_string(),
            port: 8080,
            host: "127.0.0.1".to_string(),
            gpu_layers: 0,
            ctx_size: 8192,
            threads: 4,
            batch_size: 512,
        }
    }
}
