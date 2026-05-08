//! Fleet inference endpoint definitions and health probing

use serde::Deserialize;
use std::time::{Duration, Instant};

/// Capacity class of a fleet node
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeCapacity {
    /// localhost — always lowest latency
    Local,
    /// 64GB+ nodes (James — Qwen2.5-72B capable)
    High,
    /// 32GB nodes (Marcus, Sophie, Priya — Qwen2.5-32B)
    Standard,
}

/// A single inference endpoint on the fleet
#[derive(Debug, Clone)]
pub struct ModelEndpoint {
    /// Human name (e.g. "james", "marcus", "local")
    pub name: String,
    /// Full base URL: http://192.168.5.108:55000
    pub base_url: String,
    /// Default model to request (node may override)
    pub model_name: String,
    /// Max context tokens this node reliably handles
    pub context_size: usize,
    /// Whether this node supports function/tool calling
    pub supports_tools: bool,
    pub capacity: NodeCapacity,
    /// Last measured round-trip latency
    pub last_latency_ms: Option<u64>,
    /// Whether last health check passed
    pub healthy: bool,
}

impl ModelEndpoint {
    pub fn new(
        name: impl Into<String>,
        base_url: impl Into<String>,
        model_name: impl Into<String>,
        context_size: usize,
        supports_tools: bool,
        capacity: NodeCapacity,
    ) -> Self {
        Self {
            name: name.into(),
            base_url: base_url.into(),
            model_name: model_name.into(),
            context_size,
            supports_tools,
            capacity,
            last_latency_ms: None,
            healthy: false,
        }
    }

    /// Chat completions URL
    pub fn chat_url(&self) -> String {
        format!("{}/v1/chat/completions", self.base_url)
    }

    /// Models list URL (used for health check)
    pub fn models_url(&self) -> String {
        format!("{}/v1/models", self.base_url)
    }

    /// Run a health check and update `healthy` + `last_latency_ms`
    pub async fn probe(&mut self, client: &reqwest::Client) {
        let start = Instant::now();
        match client
            .get(&self.models_url())
            .timeout(Duration::from_millis(800))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                self.last_latency_ms = Some(start.elapsed().as_millis() as u64);
                self.healthy = true;
            }
            _ => {
                self.healthy = false;
                self.last_latency_ms = None;
            }
        }
    }

    /// Score this endpoint for routing (lower = preferred)
    pub fn routing_score(&self) -> u64 {
        if !self.healthy {
            return u64::MAX;
        }
        let latency = self.last_latency_ms.unwrap_or(9999);
        let capacity_bonus: u64 = match self.capacity {
            NodeCapacity::Local => 0,
            NodeCapacity::High => 100,
            NodeCapacity::Standard => 200,
        };
        latency + capacity_bonus
    }
}

/// OpenAI-compatible /v1/models response
#[derive(Debug, Deserialize)]
pub struct ModelsResponse {
    pub data: Vec<ModelData>,
}

#[derive(Debug, Deserialize)]
pub struct ModelData {
    pub id: String,
}

/// Known fleet endpoints — mirrors ForgeFleet fleet config
pub fn fleet_endpoints() -> Vec<ModelEndpoint> {
    vec![
        // Local LLM server (aura-llm-server + llama.cpp, auto-detects hardware)
        ModelEndpoint::new(
            "local",
            "http://localhost:8080",
            "local-model",
            8192,
            false,  // local models may not support tools
            NodeCapacity::Local,
        ),
        // James — Mac mini 64GB, highest capacity
        ModelEndpoint::new(
            "james",
            "http://192.168.5.108:55000",
            "Qwen/Qwen2.5-72B-Instruct-GGUF",
            65536,
            true,
            NodeCapacity::High,
        ),
        // Marcus — HP Pavilion 32GB
        ModelEndpoint::new(
            "marcus",
            "http://192.168.5.102:55000",
            "Qwen/Qwen2.5-Coder-32B-Instruct-GGUF",
            32768,
            true,
            NodeCapacity::Standard,
        ),
        // Sophie — Dell OptiPlex 32GB
        ModelEndpoint::new(
            "sophie",
            "http://192.168.5.103:55000",
            "Qwen/Qwen2.5-Coder-32B-Instruct-GGUF",
            32768,
            true,
            NodeCapacity::Standard,
        ),
        // Priya — GMKtec 32GB
        ModelEndpoint::new(
            "priya",
            "http://192.168.5.104:55000",
            "Qwen/Qwen2.5-Coder-32B-Instruct-GGUF",
            32768,
            true,
            NodeCapacity::Standard,
        ),
    ]
}
