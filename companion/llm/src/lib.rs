//! AuraOS AI Companion — LLM Runtime
//!
//! Routes generation requests to the ForgeFleet inference network (port 55000)
//! or falls back to a local model. All nodes expose an OpenAI-compatible API.
//!
//! Priority order:
//!   1. Local model (localhost:55000) — zero latency, always preferred
//!   2. High-capacity fleet node (James 64GB, picks highest headroom)
//!   3. Standard fleet node (Marcus/Sophie/Priya 32GB)
//!   4. Error if all nodes unreachable

pub mod client;
pub mod context;
pub mod endpoint;
pub mod router;
pub mod tools;

pub use client::LlmClient;
pub use context::ConversationContext;
pub use endpoint::{ModelEndpoint, NodeCapacity};
pub use router::{LlmRouter, RouterConfig};
pub use tools::{Tool, ToolCall, ToolParam, system_tools};

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ── Core types ────────────────────────────────────────────────────────────────

/// A message in the conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: Role::System, content: content.into(), tool_call_id: None }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self { role: Role::User, content: content.into(), tool_call_id: None }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: Role::Assistant, content: content.into(), tool_call_id: None }
    }

    pub fn tool_result(call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: Role::Tool,
            content: content.into(),
            tool_call_id: Some(call_id.into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// Generation request
#[derive(Debug, Clone)]
pub struct GenerateRequest {
    pub messages: Vec<Message>,
    pub tools: Vec<Tool>,
    pub max_tokens: Option<u32>,
    pub temperature: f32,
    pub stream: bool,
}

impl GenerateRequest {
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            messages,
            tools: vec![],
            max_tokens: Some(2048),
            temperature: 0.7,
            stream: false,
        }
    }

    pub fn with_tools(mut self, tools: Vec<Tool>) -> Self {
        self.tools = tools;
        self
    }

    pub fn with_temperature(mut self, temp: f32) -> Self {
        self.temperature = temp;
        self
    }
}

/// Generation response
#[derive(Debug, Clone)]
pub struct GenerateResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: FinishReason,
    pub tokens_used: u32,
    pub endpoint_used: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Stop,
    ToolCall,
    Length,
    Error,
}

/// Supported model formats (local only — fleet nodes self-report)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFormat {
    GGUF,
    SafeTensors,
    ONNX,
}

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("no inference endpoints available")]
    NoEndpointsAvailable,
    #[error("all endpoints failed: {0}")]
    AllFailed(String),
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("endpoint returned error: {status} — {message}")]
    ApiError { status: u16, message: String },
}
