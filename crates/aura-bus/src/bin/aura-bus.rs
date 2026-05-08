//! AuraOS Event Bus broker daemon
//!
//! Listens on /run/auraos/bus.sock (Unix socket).
//! One thread per connected client.
//! Routes pub/sub messages between services.
//!
//! Security:
//! - Socket permissions: 0o660 (owner + group only)
//! - SO_PEERCRED validation on Linux (logs peer UID)
//! - Max payload size enforcement (1 MiB)

use aura_bus::protocol::{BusMsg, BusOp, topic_matches};
use aura_bus::bus_socket;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Maximum allowed JSON payload size in bytes.
const MAX_PAYLOAD_BYTES: usize = 1 * 1024 * 1024;

fn main() {
    env_logger::init();
    let sock_path = bus_socket();
    println!("AuraOS Event Bus starting...");
    println!("  Socket: {}", sock_path);

    // Remove stale socket
    if let Some(parent) = std::path::Path::new(&sock_path).parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let _ = std::fs::remove_file(&sock_path);

    let listener = UnixListener::bind(&sock_path).expect("failed to bind bus socket");

    // Restrict socket to owner/group only (0o660) — SO_PEERCRED validates peer UID
    std::fs::set_permissions(&sock_path,
        std::os::unix::fs::PermissionsExt::from_mode(0o660)).ok();

    let broker = Arc::new(Broker::new());

    println!("  Bus ready — accepting connections.");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // Validate peer credentials on Linux
                if let Some((pid, uid, _gid)) = peer_credentials(&stream) {
                    log::debug!("[bus] Connection from pid={pid} uid={uid}");
                    // TODO: maintain service allowlist and reject unknown UIDs
                }

                let broker = Arc::clone(&broker);
                std::thread::spawn(move || {
                    handle_client(stream, broker);
                });
            }
            Err(e) => log::error!("Accept error: {}", e),
        }
    }
}

/// Retrieve peer credentials from a Unix socket.
/// Returns (pid, uid, gid) on Linux; None on other platforms.
#[cfg(target_os = "linux")]
fn peer_credentials(stream: &UnixStream) -> Option<(u32, u32, u32)> {
    use std::os::fd::AsRawFd;
    unsafe {
        let mut cred: libc::ucred = std::mem::zeroed();
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let ret = libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            &mut cred as *mut _ as *mut libc::c_void,
            &mut len,
        );
        if ret == 0 {
            Some((cred.pid as u32, cred.uid as u32, cred.gid as u32))
        } else {
            None
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn peer_credentials(_stream: &UnixStream) -> Option<(u32, u32, u32)> {
    None
}

// ── Broker ────────────────────────────────────────────────────────────────────

struct Subscription {
    topic_pattern: String,
    sender: Arc<Mutex<UnixStream>>,
}

struct Broker {
    subs: Mutex<Vec<Subscription>>,
    client_count: Mutex<u32>,
}

impl Broker {
    fn new() -> Self {
        Self {
            subs: Mutex::new(Vec::new()),
            client_count: Mutex::new(0),
        }
    }

    fn add_subscription(&self, pattern: String, sender: Arc<Mutex<UnixStream>>) {
        let mut subs = self.subs.lock().unwrap();
        subs.push(Subscription { topic_pattern: pattern, sender });
    }

    fn remove_subscriptions(&self, sender_ptr: usize) {
        let mut subs = self.subs.lock().unwrap();
        subs.retain(|s| {
            Arc::as_ptr(&s.sender) as usize != sender_ptr
        });
    }

    fn remove_subscription_for(&self, sender_ptr: usize, pattern: &str) {
        let mut subs = self.subs.lock().unwrap();
        subs.retain(|s| {
            !(Arc::as_ptr(&s.sender) as usize == sender_ptr && s.topic_pattern == pattern)
        });
    }

    /// Fan out a published event to all matching subscribers.
    /// Preserves the optional request `id` so request/reply correlation works.
    fn fanout(&self, topic: &str, from: &str, payload: serde_json::Value, id: Option<String>) {
        let mut event = BusMsg::event(topic, from, payload);
        event.id = id;
        let line = format!("{}\n", event.serialize());

        let subs = self.subs.lock().unwrap();
        let mut dead = Vec::new();

        for sub in subs.iter() {
            if topic_matches(&sub.topic_pattern, topic) {
                let mut writer = sub.sender.lock().unwrap();
                if writer.write_all(line.as_bytes()).is_err() {
                    dead.push(Arc::as_ptr(&sub.sender) as usize);
                }
            }
        }

        drop(subs);

        // Clean up dead subscribers
        if !dead.is_empty() {
            let mut subs = self.subs.lock().unwrap();
            subs.retain(|s| !dead.contains(&(Arc::as_ptr(&s.sender) as usize)));
        }
    }

    fn connect(&self) -> u32 {
        let mut count = self.client_count.lock().unwrap();
        *count += 1;
        *count
    }

    fn disconnect(&self) {
        let mut count = self.client_count.lock().unwrap();
        if *count > 0 { *count -= 1; }
    }

    fn client_count(&self) -> u32 {
        *self.client_count.lock().unwrap()
    }
}

// ── Client handler ────────────────────────────────────────────────────────────

fn handle_client(stream: UnixStream, broker: Arc<Broker>) {
    let id = broker.connect();
    log::debug!("[bus] Client #{} connected ({} total)", id, broker.client_count());

    let writer = Arc::new(Mutex::new(stream.try_clone().expect("clone stream")));
    let writer_ptr = Arc::as_ptr(&writer) as usize;
    let mut reader = BufReader::new(stream);
    let mut service_name = format!("client-{}", id);

    // Set a generous read timeout
    reader.get_ref().set_read_timeout(Some(Duration::from_secs(60))).ok();

    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break, // EOF — client disconnected
            Ok(n) => {
                // Enforce max payload size
                if n > MAX_PAYLOAD_BYTES {
                    log::warn!("[bus] Payload too large from {}: {} bytes", service_name, n);
                    let _ = send_err(&writer, "payload too large");
                    continue;
                }

                let line = line.trim();
                if line.is_empty() { continue; }

                let msg = match BusMsg::deserialize(line) {
                    Ok(m) => m,
                    Err(e) => {
                        log::warn!("[bus] Parse error from {}: {} — {:?}", service_name, e, line);
                        send_err(&writer, "parse error");
                        continue;
                    }
                };

                match msg.op {
                    BusOp::Pub => {
                        let topic = msg.topic.as_deref().unwrap_or("");
                        let from = msg.from.as_deref().unwrap_or(&service_name).to_string();
                        let payload = msg.payload.unwrap_or(serde_json::Value::Null);

                        // If from includes a service name, update our display name
                        if msg.from.is_some() {
                            service_name = from.clone();
                        }

                        log::debug!("[bus] pub '{}' from '{}'", topic, from);
                        broker.fanout(topic, &from, payload, None);
                        let _ = send_msg(&writer, &BusMsg::ack());
                    }

                    BusOp::Sub => {
                        let pattern = msg.topic.clone().unwrap_or_default();
                        log::debug!("[bus] sub '{}' from '{}'", pattern, service_name);
                        broker.add_subscription(pattern, Arc::clone(&writer));
                        let _ = send_msg(&writer, &BusMsg::ack());
                    }

                    BusOp::Unsub => {
                        let pattern = msg.topic.clone().unwrap_or_default();
                        log::debug!("[bus] unsub '{}' from '{}'", pattern, service_name);
                        broker.remove_subscription_for(writer_ptr, &pattern);
                        let _ = send_msg(&writer, &BusMsg::ack());
                    }

                    BusOp::Ping => {
                        let _ = send_msg(&writer, &BusMsg::pong());
                    }

                    BusOp::Req => {
                        // Request/reply: for now, broker doesn't handle requests itself.
                        // Fan out as a regular event so a registered handler can reply.
                        let topic = msg.topic.as_deref().unwrap_or("");
                        let from = msg.from.as_deref().unwrap_or(&service_name).to_string();
                        let payload = msg.payload.unwrap_or(serde_json::Value::Null);
                        log::debug!("[bus] req '{}' from '{}'", topic, from);
                        broker.fanout(topic, &from, payload, msg.id.clone());
                    }

                    _ => {
                        log::debug!("[bus] Unexpected op from {}: {:?}", service_name, msg.op);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::TimedOut => {
                // Idle timeout — send ping
                if send_msg(&writer, &BusMsg::ping()).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }

    broker.remove_subscriptions(writer_ptr);
    broker.disconnect();
    log::debug!("[bus] Client '{}' disconnected ({} remaining)", service_name, broker.client_count());
}

fn send_msg(writer: &Arc<Mutex<UnixStream>>, msg: &BusMsg) -> std::io::Result<()> {
    let mut w = writer.lock().unwrap();
    let line = format!("{}\n", msg.serialize());
    w.write_all(line.as_bytes())?;
    w.flush()
}

fn send_err(writer: &Arc<Mutex<UnixStream>>, error: &str) {
    let msg = BusMsg {
        op: BusOp::Err,
        error: Some(error.to_string()),
        topic: None, from: None, payload: None, ts: None, id: None, ok: None,
    };
    send_msg(writer, &msg).ok();
}
