//! AuraOS Event Bus — inter-service IPC
//!
//! Unix socket broker at /run/auraos/bus.sock
//! Line-delimited JSON protocol. No dependencies on async runtimes.
//!
//! Protocol:
//!   Client → Broker:
//!     {"op":"pub","topic":"presence.changed","payload":{...}}
//!     {"op":"sub","topic":"presence.changed"}
//!     {"op":"unsub","topic":"presence.changed"}
//!     {"op":"req","id":"<uuid>","topic":"session.get_active","payload":{}}
//!     {"op":"ping"}
//!
//!   Broker → Client:
//!     {"op":"event","topic":"presence.changed","from":"aura-presence","payload":{...},"ts":1234}
//!     {"op":"rep","id":"<uuid>","ok":true,"payload":{...}}
//!     {"op":"rep","id":"<uuid>","ok":false,"error":"..."}
//!     {"op":"pong"}
//!     {"op":"ack"}
//!
//! Topics (dot-separated, wildcard * at end):
//!   presence.changed      — PresenceState changed
//!   presence.user.*       — user-specific presence events
//!   session.switched      — active user session changed
//!   session.suspended     — a session was suspended
//!   session.resumed       — a session was resumed
//!   network.changed       — connectivity state changed
//!   companion.speaking    — companion started/stopped speaking
//!   companion.listening   — companion is listening for input
//!   user.recognized       — biometric recognition fired
//!   system.shutdown       — graceful shutdown requested

pub mod protocol;
pub mod client;
pub mod signals;

pub use client::BusClient;
pub use protocol::{BusMsg, BusOp};

/// Returns the bus socket path.
/// Checks `AURA_BUS_SOCKET` env var first, falls back to default.
pub fn bus_socket() -> String {
    std::env::var("AURA_BUS_SOCKET")
        .unwrap_or_else(|_| "/run/auraos/bus.sock".to_string())
}

/// Legacy constant — prefer `bus_socket()` for runtime configurability.
pub const BUS_SOCK: &str = "/run/auraos/bus.sock";
