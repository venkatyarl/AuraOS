//! HTTP client for OpenAI-compatible inference endpoints

use crate::{
    FinishReason, GenerateRequest, GenerateResponse, LlmError, Role,
    endpoint::ModelEndpoint,
    tools::ToolCall,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

/// Thin async client for one inference endpoint
pub struct LlmClient {
    http: reqwest::Client,
}

impl LlmClient {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("failed to build HTTP client");
        Self { http }
    }

    /// Send a chat completion request to a specific endpoint
    pub async fn generate(
        &self,
        endpoint: &ModelEndpoint,
        req: &GenerateRequest,
    ) -> Result<GenerateResponse, LlmError> {
        let body = build_request_body(endpoint, req);

        log::debug!(
            "LLM request → {} ({}) — {} messages",
            endpoint.name,
            endpoint.chat_url(),
            req.messages.len()
        );

        let resp = self
            .http
            .post(&endpoint.chat_url())
            .json(&body)
            .timeout(Duration::from_secs(120))
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let msg = resp.text().await.unwrap_or_default();
            return Err(LlmError::ApiError {
                status: status.as_u16(),
                message: msg,
            });
        }

        let raw: ChatCompletionResponse = resp.json().await?;
        parse_response(raw, &endpoint.name)
    }

    /// Health-probe an endpoint (non-mutating — returns latency ms or None)
    pub async fn probe(&self, endpoint: &ModelEndpoint) -> Option<u64> {
        let start = std::time::Instant::now();
        let resp = self
            .http
            .get(&endpoint.models_url())
            .timeout(Duration::from_millis(800))
            .send()
            .await;
        match resp {
            Ok(r) if r.status().is_success() => {
                Some(start.elapsed().as_millis() as u64)
            }
            _ => None,
        }
    }
}

impl Default for LlmClient {
    fn default() -> Self {
        Self::new()
    }
}

// ── OpenAI wire types ─────────────────────────────────────────────────────────

#[derive(Serialize)]
struct ChatCompletionRequest {
    model: String,
    messages: Vec<WireMessage>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    temperature: f32,
    stream: bool,
}

#[derive(Serialize)]
struct WireMessage {
    role: &'static str,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: Option<String>,
    tool_calls: Option<Vec<WireToolCall>>,
}

#[derive(Deserialize)]
struct WireToolCall {
    id: String,
    function: WireFunction,
}

#[derive(Deserialize)]
struct WireFunction {
    name: String,
    arguments: String,
}

#[derive(Deserialize)]
struct Usage {
    total_tokens: u32,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn build_request_body(endpoint: &ModelEndpoint, req: &GenerateRequest) -> ChatCompletionRequest {
    let messages = req
        .messages
        .iter()
        .map(|m| WireMessage {
            role: match m.role {
                Role::System => "system",
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::Tool => "tool",
            },
            content: m.content.clone(),
            tool_call_id: m.tool_call_id.clone(),
        })
        .collect();

    let tools = if endpoint.supports_tools && !req.tools.is_empty() {
        req.tools.iter().map(|t| t.to_openai_schema()).collect()
    } else {
        vec![]
    };

    ChatCompletionRequest {
        model: endpoint.model_name.clone(),
        messages,
        tools,
        max_tokens: req.max_tokens,
        temperature: req.temperature,
        stream: req.stream,
    }
}

fn parse_response(
    raw: ChatCompletionResponse,
    endpoint_name: &str,
) -> Result<GenerateResponse, LlmError> {
    let choice = raw.choices.into_iter().next().ok_or_else(|| {
        LlmError::ApiError {
            status: 200,
            message: "empty choices array".into(),
        }
    })?;

    let finish_reason = match choice.finish_reason.as_deref() {
        Some("stop") => FinishReason::Stop,
        Some("tool_calls") | Some("function_call") => FinishReason::ToolCall,
        Some("length") => FinishReason::Length,
        _ => FinishReason::Stop,
    };

    let content = choice.message.content.unwrap_or_default();

    let tool_calls = choice
        .message
        .tool_calls
        .unwrap_or_default()
        .into_iter()
        .map(|tc| {
            let arguments: Value =
                serde_json::from_str(&tc.function.arguments).unwrap_or(Value::Null);
            ToolCall {
                id: tc.id,
                name: tc.function.name,
                arguments,
            }
        })
        .collect();

    let tokens_used = raw.usage.map(|u| u.total_tokens).unwrap_or(0);

    Ok(GenerateResponse {
        content,
        tool_calls,
        finish_reason,
        tokens_used,
        endpoint_used: endpoint_name.to_string(),
    })
}
