//! Tool definitions for OS control via the companion

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A tool the companion can invoke to control the OS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: Vec<ToolParam>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParam {
    pub name: String,
    pub param_type: String,
    pub description: String,
    pub required: bool,
}

/// A tool call returned by the model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

impl Tool {
    /// Convert to OpenAI function-call JSON schema
    pub fn to_openai_schema(&self) -> Value {
        let mut properties = serde_json::Map::new();
        let mut required = Vec::new();

        for param in &self.parameters {
            properties.insert(
                param.name.clone(),
                serde_json::json!({
                    "type": param.param_type,
                    "description": param.description,
                }),
            );
            if param.required {
                required.push(param.name.clone());
            }
        }

        serde_json::json!({
            "type": "function",
            "function": {
                "name": self.name,
                "description": self.description,
                "parameters": {
                    "type": "object",
                    "properties": properties,
                    "required": required,
                }
            }
        })
    }
}

/// Built-in OS tools available to the companion
pub fn system_tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "open_surface".into(),
            description: "Open an application or surface by name or intent".into(),
            parameters: vec![
                ToolParam {
                    name: "query".into(),
                    param_type: "string".into(),
                    description: "What app or content to open".into(),
                    required: true,
                },
            ],
        },
        Tool {
            name: "find_particle".into(),
            description: "Search DEFS for files, documents, or data by name or content".into(),
            parameters: vec![
                ToolParam {
                    name: "query".into(),
                    param_type: "string".into(),
                    description: "Search query (name, content, or semantic)".into(),
                    required: true,
                },
                ToolParam {
                    name: "trust_zone".into(),
                    param_type: "string".into(),
                    description: "Restrict to trust zone: personal | family | institutional | guest".into(),
                    required: false,
                },
            ],
        },
        Tool {
            name: "system_setting".into(),
            description: "Read or change any AuraOS system setting. Domain.key format. Available domains: display (brightness, night_mode), audio (volume, mute), network (wifi, dns), power (profile), idle (timeout), settings (any store key), bluetooth (scan), clipboard (set), usb (eject), update (check, apply, channel), bundle (install, uninstall), llm (load, unload), session (lock, logout)".into(),
            parameters: vec![
                ToolParam {
                    name: "setting".into(),
                    param_type: "string".into(),
                    description: "Setting key in domain.key format (e.g. display.brightness=75, audio.volume=50, network.wifi=MyNetwork, power.profile=balanced, update.channel=stable, llm.load=llama-3.2-3b)".into(),
                    required: true,
                },
                ToolParam {
                    name: "value".into(),
                    param_type: "string".into(),
                    description: "New value (omit to read current value)".into(),
                    required: false,
                },
            ],
        },
        Tool {
            name: "query_state".into(),
            description: "Query any AuraOS system state. Available keys: time, date, uptime, battery, thermal, power, display, audio, network, bluetooth, notifications, clipboard, idle, usb, bundles, updates, llm, presence, time_sync".into(),
            parameters: vec![
                ToolParam {
                    name: "key".into(),
                    param_type: "string".into(),
                    description: "State key to query".into(),
                    required: true,
                },
            ],
        },
        Tool {
            name: "send_message".into(),
            description: "Send a message to a contact via available messaging services".into(),
            parameters: vec![
                ToolParam {
                    name: "to".into(),
                    param_type: "string".into(),
                    description: "Recipient name or contact identifier".into(),
                    required: true,
                },
                ToolParam {
                    name: "body".into(),
                    param_type: "string".into(),
                    description: "Message text".into(),
                    required: true,
                },
                ToolParam {
                    name: "channel".into(),
                    param_type: "string".into(),
                    description: "Preferred channel: sms | email | slack | auto".into(),
                    required: false,
                },
            ],
        },
        Tool {
            name: "set_reminder".into(),
            description: "Set a timed reminder for the user".into(),
            parameters: vec![
                ToolParam {
                    name: "text".into(),
                    param_type: "string".into(),
                    description: "Reminder text to show when triggered".into(),
                    required: true,
                },
                ToolParam {
                    name: "when".into(),
                    param_type: "string".into(),
                    description: "When to remind: ISO 8601 datetime or natural language".into(),
                    required: true,
                },
            ],
        },
        Tool {
            name: "execute_intent".into(),
            description: "Route an intent through the AuraOS intent layer for complex multi-step tasks".into(),
            parameters: vec![
                ToolParam {
                    name: "intent".into(),
                    param_type: "string".into(),
                    description: "The intent action (e.g. book_flight, play_music)".into(),
                    required: true,
                },
                ToolParam {
                    name: "params".into(),
                    param_type: "string".into(),
                    description: "JSON string of intent parameters".into(),
                    required: false,
                },
            ],
        },
        Tool {
            name: "query_fabric".into(),
            description: "Route a computation to the Fabric distributed mesh (use for heavy workloads)".into(),
            parameters: vec![
                ToolParam {
                    name: "bundle_id".into(),
                    param_type: "string".into(),
                    description: "App bundle to invoke on the mesh (e.g. com.auraos.analysis)".into(),
                    required: true,
                },
                ToolParam {
                    name: "method".into(),
                    param_type: "string".into(),
                    description: "Service layer method to call".into(),
                    required: true,
                },
                ToolParam {
                    name: "payload".into(),
                    param_type: "string".into(),
                    description: "JSON payload for the method".into(),
                    required: false,
                },
            ],
        },
    ]
}
