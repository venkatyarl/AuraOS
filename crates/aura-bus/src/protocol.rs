//! Wire protocol — line-delimited JSON

use serde::{Serialize, Deserialize};
use serde_json::Value;

/// A message on the bus (both directions)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusMsg {
    pub op: BusOp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,           // request/reply correlation ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<u64>,              // unix seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ok: Option<bool>,             // for rep
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,        // for rep when ok=false
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BusOp {
    /// Publish an event
    Pub,
    /// Subscribe to a topic
    Sub,
    /// Unsubscribe from a topic
    Unsub,
    /// Request (expects a reply)
    Req,
    /// Reply to a request
    Rep,
    /// Broker delivers event to subscriber
    Event,
    /// Keepalive
    Ping,
    Pong,
    /// Acknowledge a pub/sub/unsub
    Ack,
    /// Error from broker
    Err,
}

impl BusMsg {
    pub fn publish(topic: impl Into<String>, from: impl Into<String>, payload: Value) -> Self {
        Self {
            op: BusOp::Pub,
            topic: Some(topic.into()),
            from: Some(from.into()),
            payload: Some(payload),
            ts: Some(now_secs()),
            id: None,
            ok: None,
            error: None,
        }
    }

    pub fn subscribe(topic: impl Into<String>) -> Self {
        Self {
            op: BusOp::Sub,
            topic: Some(topic.into()),
            from: None,
            payload: None,
            ts: None,
            id: None,
            ok: None,
            error: None,
        }
    }

    pub fn ping() -> Self {
        Self { op: BusOp::Ping, topic: None, from: None, payload: None, ts: None, id: None, ok: None, error: None }
    }

    pub fn ack() -> Self {
        Self { op: BusOp::Ack, topic: None, from: None, payload: None, ts: None, id: None, ok: None, error: None }
    }

    pub fn pong() -> Self {
        Self { op: BusOp::Pong, topic: None, from: None, payload: None, ts: None, id: None, ok: None, error: None }
    }

    pub fn event(topic: impl Into<String>, from: impl Into<String>, payload: Value) -> Self {
        Self {
            op: BusOp::Event,
            topic: Some(topic.into()),
            from: Some(from.into()),
            payload: Some(payload),
            ts: Some(now_secs()),
            id: None,
            ok: None,
            error: None,
        }
    }

    pub fn reply_ok(id: impl Into<String>, payload: Value) -> Self {
        Self {
            op: BusOp::Rep,
            id: Some(id.into()),
            ok: Some(true),
            payload: Some(payload),
            topic: None,
            from: None,
            ts: Some(now_secs()),
            error: None,
        }
    }

    pub fn reply_err(id: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            op: BusOp::Rep,
            id: Some(id.into()),
            ok: Some(false),
            error: Some(error.into()),
            payload: None,
            topic: None,
            from: None,
            ts: Some(now_secs()),
        }
    }

    pub fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn deserialize(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

/// Topic matching — supports exact match and prefix wildcard (e.g. "presence.*")
pub fn topic_matches(pattern: &str, topic: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix(".*") {
        return topic.starts_with(prefix) && (topic.len() == prefix.len() || topic.as_bytes().get(prefix.len()) == Some(&b'.'));
    }
    pattern == topic
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::topic_matches;

    #[test]
    fn test_exact_match() {
        assert!(topic_matches("presence.changed", "presence.changed"));
        assert!(!topic_matches("presence.changed", "presence.updated"));
    }

    #[test]
    fn test_wildcard() {
        assert!(topic_matches("presence.*", "presence.changed"));
        assert!(topic_matches("presence.*", "presence.updated"));
        assert!(!topic_matches("presence.*", "session.switched"));
        // Should not match "presencefoo"
        assert!(!topic_matches("presence.*", "presencefoo"));
    }

    #[test]
    fn test_global_wildcard() {
        assert!(topic_matches("*", "anything.at.all"));
    }
}
