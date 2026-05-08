//! BusClient — connect to the bus broker and send/receive messages
//!
//! Blocking (thread-per-service). No async required.
//!
//! Usage:
//!   let mut client = BusClient::connect("aura-presence")?;
//!   client.publish("presence.changed", json!({"user": "active"}))?;
//!   client.subscribe("session.switched")?;
//!   loop {
//!       if let Some(msg) = client.recv()? {
//!           // handle event
//!       }
//!   }

use crate::protocol::BusMsg;
use crate::{bus_socket, BUS_SOCK};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

#[derive(Debug)]
pub enum BusError {
    NotRunning,
    Io(std::io::Error),
    Protocol(String),
    Timeout,
}

impl From<std::io::Error> for BusError {
    fn from(e: std::io::Error) -> Self { BusError::Io(e) }
}

impl std::fmt::Display for BusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BusError::NotRunning => write!(f, "aura-bus not running ({})", BUS_SOCK),
            BusError::Io(e) => write!(f, "IO: {}", e),
            BusError::Protocol(s) => write!(f, "Protocol: {}", s),
            BusError::Timeout => write!(f, "Timeout"),
        }
    }
}

pub struct BusClient {
    service_name: String,
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

impl BusClient {
    /// Connect to the bus broker. Returns Err if bus isn't running.
    pub fn connect(service_name: &str) -> Result<Self, BusError> {
        Self::connect_path(service_name, &bus_socket())
    }

    pub fn connect_path(service_name: &str, path: &str) -> Result<Self, BusError> {
        let stream = UnixStream::connect(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound
                || e.kind() == std::io::ErrorKind::ConnectionRefused
            {
                BusError::NotRunning
            } else {
                BusError::Io(e)
            }
        })?;

        stream.set_read_timeout(Some(Duration::from_millis(100)))?;

        let writer = stream.try_clone()?;
        let reader = BufReader::new(stream);

        Ok(Self {
            service_name: service_name.to_string(),
            writer,
            reader,
        })
    }

    /// Try to connect, retry up to `attempts` times with `delay` between
    pub fn connect_retry(service_name: &str, attempts: u32, delay: Duration) -> Result<Self, BusError> {
        let mut last_err = BusError::NotRunning;
        for i in 0..attempts {
            match Self::connect(service_name) {
                Ok(c) => return Ok(c),
                Err(e) => {
                    last_err = e;
                    if i + 1 < attempts {
                        std::thread::sleep(delay);
                    }
                }
            }
        }
        Err(last_err)
    }

    /// Publish an event to a topic
    pub fn publish(&mut self, topic: &str, payload: Value) -> Result<(), BusError> {
        let msg = BusMsg::publish(topic, &self.service_name, payload);
        self.send(&msg)
    }

    /// Subscribe to a topic (can use "topic.*" wildcards)
    pub fn subscribe(&mut self, topic: &str) -> Result<(), BusError> {
        let msg = BusMsg::subscribe(topic);
        self.send(&msg)
    }

    /// Receive the next message (non-blocking — returns None if nothing ready)
    pub fn recv(&mut self) -> Result<Option<BusMsg>, BusError> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => Err(BusError::Protocol("Connection closed".to_string())),
            Ok(_) => {
                let line = line.trim();
                if line.is_empty() {
                    return Ok(None);
                }
                BusMsg::deserialize(line)
                    .map(Some)
                    .map_err(|e| BusError::Protocol(e.to_string()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::TimedOut => Ok(None),
            Err(e) => Err(BusError::Io(e)),
        }
    }

    /// Blocking recv — waits until a message arrives
    pub fn recv_blocking(&mut self) -> Result<BusMsg, BusError> {
        // Temporarily remove timeout
        self.writer.set_nonblocking(false).ok();
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => Err(BusError::Protocol("Connection closed".to_string())),
            Ok(_) => {
                BusMsg::deserialize(line.trim())
                    .map_err(|e| BusError::Protocol(e.to_string()))
            }
            Err(e) => Err(BusError::Io(e)),
        }
    }

    /// Drain all pending messages without blocking
    pub fn drain(&mut self) -> Vec<BusMsg> {
        let mut msgs = Vec::new();
        loop {
            match self.recv() {
                Ok(Some(msg)) => msgs.push(msg),
                _ => break,
            }
        }
        msgs
    }

    pub fn send(&mut self, msg: &BusMsg) -> Result<(), BusError> {
        let mut line = msg.serialize();
        line.push('\n');
        self.writer.write_all(line.as_bytes())?;
        self.writer.flush()?;
        Ok(())
    }

    pub fn service_name(&self) -> &str {
        &self.service_name
    }
}

/// A convenience wrapper that silently skips bus operations if the bus isn't running.
/// Auto-reconnects when the bus becomes available (handles boot-time race).
pub struct OptionalBusClient {
    inner: Option<BusClient>,
    service_name: String,
    /// Topics to re-subscribe after reconnect
    subscriptions: Vec<String>,
    /// Seconds between reconnect attempts
    last_reconnect_attempt: std::time::Instant,
    reconnect_interval: Duration,
}

impl OptionalBusClient {
    pub fn connect(service_name: &str) -> Self {
        let inner = match BusClient::connect(service_name) {
            Ok(c) => {
                log::info!("[bus] Connected as '{}'", service_name);
                Some(c)
            }
            Err(_) => {
                log::debug!("[bus] Not ready yet — will retry");
                None
            }
        };
        Self {
            inner,
            service_name: service_name.to_string(),
            subscriptions: Vec::new(),
            last_reconnect_attempt: std::time::Instant::now(),
            reconnect_interval: Duration::from_secs(3),
        }
    }

    /// Try to reconnect if disconnected and enough time has passed
    fn maybe_reconnect(&mut self) {
        if self.inner.is_some() { return; }
        if self.last_reconnect_attempt.elapsed() < self.reconnect_interval { return; }

        self.last_reconnect_attempt = std::time::Instant::now();

        match BusClient::connect(&self.service_name) {
            Ok(mut c) => {
                // Re-subscribe to all topics
                for topic in &self.subscriptions.clone() {
                    if let Err(e) = c.subscribe(topic) {
                        log::warn!("[bus] re-subscribe '{}' failed: {}", topic, e);
                    }
                }
                log::info!("[bus] Reconnected as '{}' (re-subscribed {} topics)",
                    self.service_name, self.subscriptions.len());
                self.inner = Some(c);
            }
            Err(_) => {}
        }
    }

    pub fn publish(&mut self, topic: &str, payload: Value) {
        self.maybe_reconnect();
        if let Some(ref mut c) = self.inner {
            if let Err(e) = c.publish(topic, payload) {
                log::warn!("[bus] publish failed: {}", e);
                self.inner = None;
            }
        }
    }

    pub fn subscribe(&mut self, topic: &str) {
        // Remember subscription for reconnects
        if !self.subscriptions.contains(&topic.to_string()) {
            self.subscriptions.push(topic.to_string());
        }

        self.maybe_reconnect();
        if let Some(ref mut c) = self.inner {
            if let Err(e) = c.subscribe(topic) {
                log::warn!("[bus] subscribe failed: {}", e);
                self.inner = None;
            }
        }
    }

    pub fn drain(&mut self) -> Vec<BusMsg> {
        self.maybe_reconnect();
        if let Some(ref mut c) = self.inner {
            c.drain()
        } else {
            Vec::new()
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_some()
    }

    /// Send a reply to a request.
    pub fn reply_ok(&mut self, id: &str, payload: Value) {
        self.maybe_reconnect();
        if let Some(ref mut c) = self.inner {
            let msg = crate::protocol::BusMsg::reply_ok(id, payload);
            if let Err(e) = c.send(&msg) {
                log::warn!("[bus] reply_ok failed: {}", e);
                self.inner = None;
            }
        }
    }

    /// Send an error reply to a request.
    pub fn reply_err(&mut self, id: &str, error: impl Into<String>) {
        self.maybe_reconnect();
        if let Some(ref mut c) = self.inner {
            let msg = crate::protocol::BusMsg::reply_err(id, error);
            if let Err(e) = c.send(&msg) {
                log::warn!("[bus] reply_err failed: {}", e);
                self.inner = None;
            }
        }
    }

    /// Send a request and wait for a reply (blocking, with timeout).
    /// Returns None if bus is unavailable or times out.
    pub fn request(&mut self, topic: &str, payload: Value, timeout: Duration) -> Option<BusMsg> {
        use std::time::Instant;

        self.maybe_reconnect();
        let client = self.inner.as_mut()?;

        let id = format!("{}-{}", self.service_name, uuid::Uuid::new_v4());
        let req = BusMsg {
            op: crate::protocol::BusOp::Req,
            topic: Some(topic.to_string()),
            from: Some(self.service_name.clone()),
            id: Some(id.clone()),
            payload: Some(payload),
            ts: Some(crate::protocol::now_secs()),
            ok: None,
            error: None,
        };

        if let Err(e) = client.send(&req) {
            log::warn!("[bus] request send failed: {}", e);
            self.inner = None;
            return None;
        }

        let start = Instant::now();
        while start.elapsed() < timeout {
            match client.recv() {
                Ok(Some(msg)) => {
                    if msg.op == crate::protocol::BusOp::Rep && msg.id.as_deref() == Some(&id) {
                        return Some(msg);
                    }
                }
                Ok(None) => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    log::warn!("[bus] request recv error: {}", e);
                    self.inner = None;
                    return None;
                }
            }
        }
        log::warn!("[bus] request timed out: {}", topic);
        None
    }
}
