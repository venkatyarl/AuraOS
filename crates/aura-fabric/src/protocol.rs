//! AuraOS Fabric Wire Protocol
//!
//! Binary framing over TCP on port 51900.
//!
//! Frame layout:
//!   [4 bytes] magic: 0x41555241 ("AURA")
//!   [1 byte]  version: 1
//!   [1 byte]  message type (FabricMsgType)
//!   [2 bytes] flags (reserved, 0x0000)
//!   [4 bytes] payload length (u32 LE)
//!   [16 bytes] request ID (UUID v4 bytes)
//!   [N bytes]  JSON payload
//!
//! Total header: 28 bytes
//!
//! All multi-byte integers are little-endian.
//! Payload is UTF-8 JSON.

use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub const FABRIC_PORT: u16 = 51900;
pub const MAGIC: [u8; 4] = *b"AURA";
pub const PROTOCOL_VERSION: u8 = 1;
pub const HEADER_LEN: usize = 28;

// ── Message types ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FabricMsgType {
    /// Handshake: device → hub
    Hello = 0x01,
    /// Handshake reply: hub → device
    HelloAck = 0x02,
    /// Invoke a service layer method
    Invoke = 0x10,
    /// Successful invocation result
    InvokeOk = 0x11,
    /// Invocation error
    InvokeErr = 0x12,
    /// Hub health/load status broadcast
    Status = 0x20,
    /// Graceful close
    Goodbye = 0xFF,
}

impl TryFrom<u8> for FabricMsgType {
    type Error = FabricError;
    fn try_from(v: u8) -> Result<Self, FabricError> {
        match v {
            0x01 => Ok(Self::Hello),
            0x02 => Ok(Self::HelloAck),
            0x10 => Ok(Self::Invoke),
            0x11 => Ok(Self::InvokeOk),
            0x12 => Ok(Self::InvokeErr),
            0x20 => Ok(Self::Status),
            0xFF => Ok(Self::Goodbye),
            other => Err(FabricError::UnknownMsgType(other)),
        }
    }
}

// ── Frame ─────────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct Frame {
    pub msg_type: FabricMsgType,
    pub request_id: [u8; 16],
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(msg_type: FabricMsgType, request_id: [u8; 16], payload: Vec<u8>) -> Self {
        Self { msg_type, request_id, payload }
    }

    /// Serialize to bytes (header + payload)
    pub fn encode(&self) -> Vec<u8> {
        let payload_len = self.payload.len() as u32;
        let mut buf = Vec::with_capacity(HEADER_LEN + self.payload.len());

        buf.extend_from_slice(&MAGIC);
        buf.push(PROTOCOL_VERSION);
        buf.push(self.msg_type as u8);
        buf.extend_from_slice(&[0x00, 0x00]); // flags
        buf.extend_from_slice(&payload_len.to_le_bytes());
        buf.extend_from_slice(&self.request_id);
        buf.extend_from_slice(&self.payload);

        buf
    }

    /// Decode from a reader (blocking)
    pub fn decode<R: Read>(reader: &mut R) -> Result<Self, FabricError> {
        let mut header = [0u8; HEADER_LEN];
        reader.read_exact(&mut header).map_err(FabricError::Io)?;

        // Validate magic
        if &header[0..4] != &MAGIC {
            return Err(FabricError::BadMagic);
        }

        let version = header[4];
        if version != PROTOCOL_VERSION {
            return Err(FabricError::UnsupportedVersion(version));
        }

        let msg_type = FabricMsgType::try_from(header[5])?;
        // flags at [6..8] — ignored for now

        let payload_len = u32::from_le_bytes([header[8], header[9], header[10], header[11]]) as usize;

        let mut request_id = [0u8; 16];
        request_id.copy_from_slice(&header[12..28]);

        // Sanity check payload size (max 64 MiB)
        if payload_len > 64 * 1024 * 1024 {
            return Err(FabricError::PayloadTooLarge(payload_len));
        }

        let mut payload = vec![0u8; payload_len];
        if payload_len > 0 {
            reader.read_exact(&mut payload).map_err(FabricError::Io)?;
        }

        Ok(Self { msg_type, request_id, payload })
    }
}

// ── Payload types (JSON) ──────────────────────────────────────────────────────

/// Sent by device on connection: identify ourselves and check capabilities
#[derive(Serialize, Deserialize, Debug)]
pub struct HelloPayload {
    pub device_id: String,
    pub device_name: String,
    pub auraos_version: String,
    pub trust_tier: u8,
    /// Bundles the device wants to run on this hub
    pub requested_bundles: Vec<String>,
}

/// Hub replies with its capabilities and installed bundles
#[derive(Serialize, Deserialize, Debug)]
pub struct HelloAckPayload {
    pub hub_id: String,
    pub hub_name: String,
    pub auraos_version: String,
    /// Which of the requested bundles are available
    pub available_bundles: Vec<String>,
    /// Current load 0.0–1.0
    pub load: f32,
    /// Whether hub accepted the connection
    pub accepted: bool,
    /// Rejection reason if not accepted
    pub reject_reason: Option<String>,
}

/// Invoke a service layer method on the hub
#[derive(Serialize, Deserialize, Debug)]
pub struct InvokePayload {
    pub bundle_id: String,
    pub method: String,
    /// JSON-encoded arguments
    pub args: serde_json::Value,
    /// Timeout hint in milliseconds
    pub timeout_ms: u32,
}

/// Successful invocation result
#[derive(Serialize, Deserialize, Debug)]
pub struct InvokeOkPayload {
    pub bundle_id: String,
    pub method: String,
    /// JSON-encoded return value
    pub result: serde_json::Value,
    /// Execution time on hub in ms
    pub exec_ms: u32,
}

/// Invocation error
#[derive(Serialize, Deserialize, Debug)]
pub struct InvokeErrPayload {
    pub bundle_id: String,
    pub method: String,
    pub error_code: String,
    pub message: String,
}

/// Hub status broadcast (sent periodically)
#[derive(Serialize, Deserialize, Debug)]
pub struct StatusPayload {
    pub hub_id: String,
    pub load: f32,
    pub active_sessions: u32,
    pub available_bundles: Vec<String>,
}

// ── Connection ────────────────────────────────────────────────────────────────

/// A synchronous Fabric connection to a hub node
pub struct FabricConn {
    stream: TcpStream,
}

impl FabricConn {
    /// Connect to a hub node (client side)
    pub fn connect(addr: std::net::SocketAddr) -> Result<Self, FabricError> {
        let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
            .map_err(FabricError::Io)?;
        stream.set_read_timeout(Some(Duration::from_secs(30))).ok();
        stream.set_write_timeout(Some(Duration::from_secs(10))).ok();
        Ok(Self { stream })
    }

    /// Wrap an already-accepted stream (server side)
    pub fn from_stream(stream: TcpStream) -> Self {
        Self { stream }
    }

    /// Send a frame
    pub fn send(&mut self, frame: &Frame) -> Result<(), FabricError> {
        self.stream.write_all(&frame.encode()).map_err(FabricError::Io)?;
        self.stream.flush().map_err(FabricError::Io)?;
        Ok(())
    }

    /// Receive a frame
    pub fn recv(&mut self) -> Result<Frame, FabricError> {
        Frame::decode(&mut self.stream)
    }

    /// Send JSON payload as a frame
    pub fn send_json<T: Serialize>(
        &mut self,
        msg_type: FabricMsgType,
        request_id: [u8; 16],
        payload: &T,
    ) -> Result<(), FabricError> {
        let json = serde_json::to_vec(payload).map_err(FabricError::Json)?;
        let frame = Frame::new(msg_type, request_id, json);
        self.send(&frame)
    }

    /// Receive and deserialize a JSON payload
    pub fn recv_json<T: for<'de> Deserialize<'de>>(&mut self) -> Result<(FabricMsgType, [u8; 16], T), FabricError> {
        let frame = self.recv()?;
        let payload: T = serde_json::from_slice(&frame.payload).map_err(FabricError::Json)?;
        Ok((frame.msg_type, frame.request_id, payload))
    }

    /// Perform the handshake and return the hub's capabilities
    pub fn handshake(&mut self, hello: HelloPayload) -> Result<HelloAckPayload, FabricError> {
        let req_id = new_request_id();
        self.send_json(FabricMsgType::Hello, req_id, &hello)?;

        let (msg_type, _, ack): (_, _, HelloAckPayload) = self.recv_json()?;
        if msg_type != FabricMsgType::HelloAck {
            return Err(FabricError::UnexpectedMsg(msg_type as u8));
        }
        if !ack.accepted {
            return Err(FabricError::Rejected(
                ack.reject_reason.unwrap_or_else(|| "no reason".into()),
            ));
        }
        Ok(ack)
    }

    /// Invoke a service method on the hub (blocking, waits for result)
    pub fn invoke(&mut self, invoke: InvokePayload) -> Result<serde_json::Value, FabricError> {
        let req_id = new_request_id();
        self.send_json(FabricMsgType::Invoke, req_id, &invoke)?;

        let frame = self.recv()?;
        match frame.msg_type {
            FabricMsgType::InvokeOk => {
                let ok: InvokeOkPayload =
                    serde_json::from_slice(&frame.payload).map_err(FabricError::Json)?;
                Ok(ok.result)
            }
            FabricMsgType::InvokeErr => {
                let err: InvokeErrPayload =
                    serde_json::from_slice(&frame.payload).map_err(FabricError::Json)?;
                Err(FabricError::RemoteError {
                    code: err.error_code,
                    message: err.message,
                })
            }
            other => Err(FabricError::UnexpectedMsg(other as u8)),
        }
    }

    /// Send goodbye and close
    pub fn close(&mut self) {
        let req_id = new_request_id();
        let frame = Frame::new(FabricMsgType::Goodbye, req_id, vec![]);
        self.send(&frame).ok();
    }
}

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum FabricError {
    Io(io::Error),
    Json(serde_json::Error),
    BadMagic,
    UnsupportedVersion(u8),
    UnknownMsgType(u8),
    UnexpectedMsg(u8),
    PayloadTooLarge(usize),
    Rejected(String),
    RemoteError { code: String, message: String },
}

impl std::fmt::Display for FabricError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "IO: {e}"),
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::BadMagic => write!(f, "bad magic bytes (not a Fabric connection)"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported protocol version {v}"),
            Self::UnknownMsgType(t) => write!(f, "unknown message type 0x{t:02x}"),
            Self::UnexpectedMsg(t) => write!(f, "unexpected message type 0x{t:02x}"),
            Self::PayloadTooLarge(n) => write!(f, "payload too large: {n} bytes"),
            Self::Rejected(r) => write!(f, "hub rejected connection: {r}"),
            Self::RemoteError { code, message } => write!(f, "remote error [{code}]: {message}"),
        }
    }
}

impl std::error::Error for FabricError {}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn new_request_id() -> [u8; 16] {
    // UUID v4 from entropy
    let u = uuid::Uuid::new_v4();
    *u.as_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip() {
        let req_id = [1u8; 16];
        let payload = br#"{"hello":"world"}"#.to_vec();
        let frame = Frame::new(FabricMsgType::Invoke, req_id, payload.clone());
        let encoded = frame.encode();

        let mut cursor = std::io::Cursor::new(&encoded);
        let decoded = Frame::decode(&mut cursor).unwrap();

        assert_eq!(decoded.msg_type, FabricMsgType::Invoke);
        assert_eq!(decoded.request_id, req_id);
        assert_eq!(decoded.payload, payload);
    }

    #[test]
    fn frame_bad_magic() {
        let mut bad = vec![0xDE, 0xAD, 0xBE, 0xEF]; // wrong magic
        bad.extend(vec![0u8; HEADER_LEN - 4]);
        let mut cursor = std::io::Cursor::new(&bad);
        assert!(matches!(Frame::decode(&mut cursor), Err(FabricError::BadMagic)));
    }

    #[test]
    fn msg_type_roundtrip() {
        for t in [
            FabricMsgType::Hello,
            FabricMsgType::HelloAck,
            FabricMsgType::Invoke,
            FabricMsgType::InvokeOk,
            FabricMsgType::InvokeErr,
            FabricMsgType::Status,
            FabricMsgType::Goodbye,
        ] {
            let byte = t as u8;
            let decoded = FabricMsgType::try_from(byte).unwrap();
            assert_eq!(decoded, t);
        }
    }
}
