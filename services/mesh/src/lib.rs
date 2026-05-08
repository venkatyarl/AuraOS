//! AuraOS Federated Device Mesh
//!
//! Device discovery, secure pairing, CRDT sync, and capability sharing.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ─── Constants ────────────────────────────────────────────────────────────────

pub const MESH_MULTICAST_ADDR: &str = "224.0.0.251:53535";
pub const MESH_TCP_PORT: u16 = 53536;
pub const BEACON_INTERVAL_SECS: u64 = 10;
pub const DEVICE_TIMEOUT_SECS: u64 = 60;

// ─── Errors ───────────────────────────────────────────────────────────────────

#[derive(Debug, thiserror::Error)]
pub enum MeshError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Crypto error: {0}")]
    Crypto(String),
    #[error("Pairing error: {0}")]
    Pairing(String),
    #[error("Address parse error: {0}")]
    AddrParse(#[from] std::net::AddrParseError),
}

// ─── Data Types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredDevice {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub capabilities: Vec<String>,
    pub auraos_version: String,
    pub last_seen: u64,
    pub paired: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beacon {
    pub device_id: String,
    pub device_name: String,
    pub device_type: String,
    pub capabilities: Vec<String>,
    pub auraos_version: String,
    pub tcp_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LwwValue {
    pub value: Value,
    pub timestamp: u64,
    pub device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MeshPayload {
    KeyExchange { public_key: String },
    PairConfirm,
    Sync { key: String, value: LwwValue },
    Clipboard { content: String },
    FileNotify { path: String },
    NotificationMirror { title: String, body: String },
    ContextShare { context: Value },
    CapabilityRequest {
        capability: String,
        params: Value,
        request_id: String,
    },
    CapabilityResponse {
        result: Value,
        request_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshMessage {
    pub payload: MeshPayload,
    pub signature: String,
    pub from: String,
}

#[derive(Debug, Clone)]
pub enum PairingEvent {
    CodeReady { device_id: String, code: String },
    PairingComplete { device_id: String },
}

// ─── Pairing Manager ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct PendingPeer {
    #[allow(dead_code)]
    device_id: String,
    public_key: VerifyingKey,
    code: String,
    #[allow(dead_code)]
    confirmed_local: bool,
}

pub struct PairingManager {
    device_id: String,
    identity: SigningKey,
    trusted_peers: Arc<Mutex<HashMap<String, VerifyingKey>>>,
    pending_peers: Arc<Mutex<HashMap<String, PendingPeer>>>,
    initiated: Arc<Mutex<HashMap<String, ()>>>,
    events: Arc<Mutex<Vec<PairingEvent>>>,
    config_dir: PathBuf,
}

impl PairingManager {
    pub fn new(device_id: String) -> Result<Self, MeshError> {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let config_dir = PathBuf::from(home).join(".config/auraos/mesh");
        std::fs::create_dir_all(&config_dir)?;
        let trusted_dir = config_dir.join("trusted");
        std::fs::create_dir_all(&trusted_dir)?;

        let identity_path = config_dir.join("identity.pem");
        let identity = if identity_path.exists() {
            let pem = std::fs::read_to_string(&identity_path)?;
            let bytes = pem_decode(&pem)?;
            let arr: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
                MeshError::Crypto("invalid identity key length".into())
            })?;
            SigningKey::from_bytes(&arr)
        } else {
            let key = SigningKey::generate(&mut OsRng);
            let pem = pem_encode("AURAOS MESH IDENTITY", &key.to_bytes());
            std::fs::write(&identity_path, pem)?;
            key
        };

        let mut trusted_peers = HashMap::new();
        if let Ok(entries) = std::fs::read_dir(&trusted_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("pem") {
                    let id = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string();
                    if let Ok(pem) = std::fs::read_to_string(&path) {
                        if let Ok(bytes) = pem_decode(&pem) {
                            if let Ok(arr) = bytes.as_slice().try_into() {
                                if let Ok(vk) = VerifyingKey::from_bytes(&arr) {
                                    trusted_peers.insert(id, vk);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            device_id,
            identity,
            trusted_peers: Arc::new(Mutex::new(trusted_peers)),
            pending_peers: Arc::new(Mutex::new(HashMap::new())),
            initiated: Arc::new(Mutex::new(HashMap::new())),
            events: Arc::new(Mutex::new(Vec::new())),
            config_dir,
        })
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn public_key_base64(&self) -> String {
        BASE64.encode(self.identity.verifying_key().to_bytes())
    }

    pub fn initiate_pairing(&self, peer_id: &str) {
        let mut initiated = self.initiated.lock().unwrap();
        initiated.insert(peer_id.to_string(), ());
    }

    pub fn is_initiated(&self, peer_id: &str) -> bool {
        self.initiated.lock().unwrap().contains_key(peer_id)
    }

    pub fn receive_key_exchange(
        &self,
        peer_id: &str,
        public_key: &VerifyingKey,
    ) -> Result<String, MeshError> {
        let code = compute_verification_code(
            &self.identity.verifying_key().to_bytes(),
            &public_key.to_bytes(),
        );

        let mut pending = self.pending_peers.lock().unwrap();
        pending.insert(
            peer_id.to_string(),
            PendingPeer {
                device_id: peer_id.to_string(),
                public_key: *public_key,
                code: code.clone(),
                confirmed_local: false,
            },
        );

        let mut events = self.events.lock().unwrap();
        events.push(PairingEvent::CodeReady {
            device_id: peer_id.to_string(),
            code: code.clone(),
        });

        Ok(code)
    }

    pub fn confirm_pairing(&self, peer_id: &str) -> Result<(), MeshError> {
        let mut pending = self.pending_peers.lock().unwrap();
        if let Some(peer) = pending.get_mut(peer_id) {
            peer.confirmed_local = true;
            let vk = peer.public_key;
            let mut trusted = self.trusted_peers.lock().unwrap();
            trusted.insert(peer_id.to_string(), vk);
            drop(trusted);

            let trusted_dir = self.config_dir.join("trusted");
            let path = trusted_dir.join(format!("{}.pem", peer_id));
            let pem = pem_encode("AURAOS MESH PEER", &vk.to_bytes());
            std::fs::write(&path, pem)?;

            pending.remove(peer_id);

            let mut events = self.events.lock().unwrap();
            events.push(PairingEvent::PairingComplete {
                device_id: peer_id.to_string(),
            });
            Ok(())
        } else {
            Err(MeshError::Pairing(format!("no pending peer {}", peer_id)))
        }
    }

    pub fn on_remote_confirm(&self, peer_id: &str) -> Result<(), MeshError> {
        let mut pending = self.pending_peers.lock().unwrap();
        if let Some(peer) = pending.get(peer_id) {
            let vk = peer.public_key;
            let mut trusted = self.trusted_peers.lock().unwrap();
            trusted.insert(peer_id.to_string(), vk);
            drop(trusted);

            let trusted_dir = self.config_dir.join("trusted");
            let path = trusted_dir.join(format!("{}.pem", peer_id));
            let pem = pem_encode("AURAOS MESH PEER", &vk.to_bytes());
            std::fs::write(&path, pem)?;

            pending.remove(peer_id);

            let mut events = self.events.lock().unwrap();
            events.push(PairingEvent::PairingComplete {
                device_id: peer_id.to_string(),
            });
            Ok(())
        } else {
            Err(MeshError::Pairing(format!("no pending peer {}", peer_id)))
        }
    }

    pub fn is_trusted(&self, peer_id: &str) -> bool {
        self.trusted_peers.lock().unwrap().contains_key(peer_id)
    }

    pub fn is_pending(&self, peer_id: &str) -> bool {
        self.pending_peers.lock().unwrap().contains_key(peer_id)
    }

    pub fn verification_code(&self, peer_id: &str) -> Option<String> {
        self.pending_peers
            .lock()
            .unwrap()
            .get(peer_id)
            .map(|p| p.code.clone())
    }

    pub fn verifying_key(&self, peer_id: &str) -> Option<VerifyingKey> {
        self.trusted_peers.lock().unwrap().get(peer_id).copied()
    }

    pub fn sign(&self, message: &[u8]) -> Vec<u8> {
        self.identity.sign(message).to_bytes().to_vec()
    }

    pub fn verify(&self, peer_id: &str, message: &[u8], signature: &[u8]) -> bool {
        if let Some(vk) = self.verifying_key(peer_id) {
            if let Ok(sig_arr) = signature.try_into() {
                let sig = Signature::from_bytes(&sig_arr);
                return vk.verify(message, &sig).is_ok();
            }
        }
        false
    }

    pub fn drain_events(&self) -> Vec<PairingEvent> {
        std::mem::take(&mut *self.events.lock().unwrap())
    }

    pub fn trusted_peer_ids(&self) -> Vec<String> {
        self.trusted_peers.lock().unwrap().keys().cloned().collect()
    }
}

fn compute_verification_code(pk1: &[u8; 32], pk2: &[u8; 32]) -> String {
    let mut combined = Vec::with_capacity(64);
    if pk1.as_slice() <= pk2.as_slice() {
        combined.extend_from_slice(pk1);
        combined.extend_from_slice(pk2);
    } else {
        combined.extend_from_slice(pk2);
        combined.extend_from_slice(pk1);
    }
    let mut hash: u64 = 14695981039346656037;
    for byte in &combined {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    format!("{:06}", hash % 1_000_000)
}

fn pem_encode(label: &str, bytes: &[u8]) -> String {
    let b64 = BASE64.encode(bytes);
    format!(
        "-----BEGIN {}-----\n{}\n-----END {}-----\n",
        label, b64, label
    )
}

fn pem_decode(pem: &str) -> Result<Vec<u8>, MeshError> {
    let lines: Vec<_> = pem.lines().collect();
    if lines.len() < 3 {
        return Err(MeshError::Crypto("invalid PEM".into()));
    }
    let b64 = lines[1..lines.len() - 1].join("");
    BASE64
        .decode(&b64)
        .map_err(|e| MeshError::Crypto(format!("base64: {}", e)))
}

// ─── Device Discovery ─────────────────────────────────────────────────────────

pub struct DeviceDiscovery {
    device_id: String,
    device_name: String,
    device_type: String,
    capabilities: Vec<String>,
    auraos_version: String,
    known_devices: Arc<Mutex<HashMap<String, DiscoveredDevice>>>,
    device_addresses: Arc<Mutex<HashMap<String, String>>>,
}

impl DeviceDiscovery {
    pub fn new(
        device_id: String,
        device_name: String,
        device_type: String,
        capabilities: Vec<String>,
        auraos_version: String,
    ) -> Self {
        Self {
            device_id,
            device_name,
            device_type,
            capabilities,
            auraos_version,
            known_devices: Arc::new(Mutex::new(HashMap::new())),
            device_addresses: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn start_background(&self) {
        let beacon = Beacon {
            device_id: self.device_id.clone(),
            device_name: self.device_name.clone(),
            device_type: self.device_type.clone(),
            capabilities: self.capabilities.clone(),
            auraos_version: self.auraos_version.clone(),
            tcp_port: MESH_TCP_PORT,
        };

        let known = Arc::clone(&self.known_devices);
        let addrs = Arc::clone(&self.device_addresses);
        let device_id = self.device_id.clone();

        std::thread::spawn(move || {
            if let Err(e) = discovery_send_loop(beacon) {
                log::warn!("[mesh-discovery] send loop failed: {}", e);
            }
        });

        std::thread::spawn(move || {
            if let Err(e) = discovery_recv_loop(known, addrs, device_id) {
                log::warn!("[mesh-discovery] recv loop failed: {}", e);
            }
        });
    }

    pub fn current_devices(&self) -> HashMap<String, DiscoveredDevice> {
        self.known_devices.lock().unwrap().clone()
    }

    pub fn device_address(&self, device_id: &str) -> Option<String> {
        self.device_addresses.lock().unwrap().get(device_id).cloned()
    }

    pub fn update_paired_status(&self, device_id: &str, paired: bool) {
        let mut known = self.known_devices.lock().unwrap();
        if let Some(dev) = known.get_mut(device_id) {
            dev.paired = paired;
        }
    }
}

fn discovery_send_loop(beacon: Beacon) -> Result<(), MeshError> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_write_timeout(Some(Duration::from_secs(5)))?;

    let json = serde_json::to_vec(&beacon)?;
    let dest: SocketAddr = MESH_MULTICAST_ADDR.parse()?;

    loop {
        match socket.send_to(&json, dest) {
            Ok(_) => log::debug!("[mesh-discovery] beacon sent"),
            Err(e) => log::warn!("[mesh-discovery] beacon send failed: {}", e),
        }
        std::thread::sleep(Duration::from_secs(BEACON_INTERVAL_SECS));
    }
}

fn discovery_recv_loop(
    known: Arc<Mutex<HashMap<String, DiscoveredDevice>>>,
    addrs: Arc<Mutex<HashMap<String, String>>>,
    our_device_id: String,
) -> Result<(), MeshError> {
    let socket = match create_multicast_socket() {
        Ok(s) => s,
        Err(e) => {
            log::warn!(
                "[mesh-discovery] multicast not available ({}), discovery disabled",
                e
            );
            return Ok(());
        }
    };
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;

    let mut buf = [0u8; 1024];
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, src)) => {
                if let Ok(beacon) = serde_json::from_slice::<Beacon>(&buf[..len]) {
                    if beacon.device_id == our_device_id {
                        continue;
                    }
                    let now = now_secs();
                    let address = format!("{}:{}", src.ip(), beacon.tcp_port);
                    {
                        let mut known = known.lock().unwrap();
                        let dev = DiscoveredDevice {
                            id: beacon.device_id.clone(),
                            name: beacon.device_name,
                            device_type: beacon.device_type,
                            capabilities: beacon.capabilities,
                            auraos_version: beacon.auraos_version,
                            last_seen: now,
                            paired: false,
                            address: Some(src.ip().to_string()),
                        };
                        known.insert(beacon.device_id.clone(), dev);
                    }
                    {
                        let mut addrs = addrs.lock().unwrap();
                        addrs.insert(beacon.device_id.clone(), address);
                    }

                    // Expire old devices
                    let now = now_secs();
                    let to_remove: Vec<String> = {
                        let known_guard = known.lock().unwrap();
                        known_guard
                            .iter()
                            .filter(|(_, d)| {
                                now.saturating_sub(d.last_seen) > DEVICE_TIMEOUT_SECS
                            })
                            .map(|(id, _)| id.clone())
                            .collect()
                    };
                    for id in to_remove {
                        let mut known_guard = known.lock().unwrap();
                        known_guard.remove(&id);
                        drop(known_guard);
                        let mut addrs_guard = addrs.lock().unwrap();
                        addrs_guard.remove(&id);
                    }
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(e) => {
                log::warn!("[mesh-discovery] recv error: {}", e);
            }
        }
    }
}

fn create_multicast_socket() -> std::io::Result<UdpSocket> {
    let socket = UdpSocket::bind("0.0.0.0:53535")?;
    socket.join_multicast_v4(
        &"224.0.0.251".parse().unwrap(),
        &"0.0.0.0".parse().unwrap(),
    )?;
    Ok(socket)
}

// ─── Mesh Sync ────────────────────────────────────────────────────────────────

pub struct MeshSync {
    device_id: String,
    listener: TcpListener,
    incoming: Arc<Mutex<Vec<(String, MeshPayload)>>>,
}

impl MeshSync {
    pub fn new(device_id: String) -> Result<Self, MeshError> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", MESH_TCP_PORT))?;
        Ok(Self {
            device_id,
            listener,
            incoming: Arc::new(Mutex::new(Vec::new())),
        })
    }

    pub fn start_listener(&self, pairing: Arc<Mutex<PairingManager>>) {
        let listener = match self.listener.try_clone() {
            Ok(l) => l,
            Err(e) => {
                log::error!("[mesh-sync] failed to clone listener: {}", e);
                return;
            }
        };
        let incoming = Arc::clone(&self.incoming);
        let device_id = self.device_id.clone();

        std::thread::spawn(move || {
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => {
                        let incoming = Arc::clone(&incoming);
                        let pairing = Arc::clone(&pairing);
                        let device_id = device_id.clone();
                        std::thread::spawn(move || {
                            if let Err(e) =
                                handle_connection(stream, incoming, pairing, device_id)
                            {
                                log::debug!("[mesh-sync] connection closed: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        log::warn!("[mesh-sync] accept error: {}", e);
                    }
                }
            }
        });
    }

    pub fn drain_incoming(&self) -> Vec<(String, MeshPayload)> {
        std::mem::take(&mut *self.incoming.lock().unwrap())
    }

    pub fn send_to(
        &self,
        addr: &str,
        payload: MeshPayload,
        pairing: &PairingManager,
    ) -> Result<(), MeshError> {
        let payload_json = serde_json::to_vec(&payload)?;
        let signature = pairing.sign(&payload_json);
        let msg = MeshMessage {
            payload,
            signature: BASE64.encode(&signature),
            from: pairing.device_id().to_string(),
        };

        let mut stream = TcpStream::connect(addr)?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        send_message(&mut stream, &msg)?;
        Ok(())
    }
}

fn handle_connection(
    mut stream: TcpStream,
    incoming: Arc<Mutex<Vec<(String, MeshPayload)>>>,
    pairing: Arc<Mutex<PairingManager>>,
    _our_device_id: String,
) -> Result<(), MeshError> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    loop {
        let msg = match recv_message(&mut stream) {
            Ok(Some(m)) => m,
            Ok(None) => break,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut
                {
                    continue;
                }
                return Err(e.into());
            }
        };

        match &msg.payload {
            MeshPayload::KeyExchange { .. } => {
                let vk = match verify_key_exchange(&msg) {
                    Some(v) => v,
                    None => {
                        log::warn!(
                            "[mesh-sync] invalid key exchange from {}",
                            msg.from
                        );
                        continue;
                    }
                };

                let should_process = {
                    let pm = pairing.lock().unwrap();
                    (pm.is_initiated(&msg.from) || pm.is_pending(&msg.from))
                        && !pm.is_trusted(&msg.from)
                };

                if should_process {
                    let need_exchange = {
                        let pm = pairing.lock().unwrap();
                        if !pm.is_pending(&msg.from) {
                            let _ = pm.receive_key_exchange(&msg.from, &vk);
                        }
                        true
                    };

                    if need_exchange {
                        let reply_msg = {
                            let pm = pairing.lock().unwrap();
                            let reply = MeshPayload::KeyExchange {
                                public_key: pm.public_key_base64(),
                            };
                            let payload_json = serde_json::to_vec(&reply)?;
                            let signature = pm.sign(&payload_json);
                            MeshMessage {
                                payload: reply,
                                signature: BASE64.encode(&signature),
                                from: pm.device_id().to_string(),
                            }
                        };
                        if let Err(e) = send_message(&mut stream, &reply_msg) {
                            log::warn!("[mesh-sync] key exchange reply failed: {}", e);
                        }
                    }
                }
            }
            MeshPayload::PairConfirm => {
                let is_pending = {
                    let pm = pairing.lock().unwrap();
                    pm.is_pending(&msg.from)
                };
                if is_pending {
                    let pm = pairing.lock().unwrap();
                    if let Err(e) = pm.on_remote_confirm(&msg.from) {
                        log::warn!("[mesh-sync] remote confirm failed: {}", e);
                    }
                }
            }
            _ => {
                let (trusted, vk_opt) = {
                    let pm = pairing.lock().unwrap();
                    let trusted = pm.is_trusted(&msg.from);
                    let vk = pm.verifying_key(&msg.from);
                    (trusted, vk)
                };
                if !trusted {
                    log::debug!(
                        "[mesh-sync] ignoring message from untrusted {}",
                        msg.from
                    );
                    continue;
                }
                if let Some(vk) = vk_opt {
                    if verify_message_signature(&msg, vk) {
                        let mut inc = incoming.lock().unwrap();
                        inc.push((msg.from.clone(), msg.payload));
                    } else {
                        log::warn!(
                            "[mesh-sync] invalid signature from {}",
                            msg.from
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn verify_key_exchange(msg: &MeshMessage) -> Option<VerifyingKey> {
    let MeshPayload::KeyExchange { public_key } = &msg.payload else {
        return None;
    };
    let pk_bytes = BASE64.decode(public_key).ok()?;
    let pk_arr: [u8; 32] = pk_bytes.as_slice().try_into().ok()?;
    let vk = VerifyingKey::from_bytes(&pk_arr).ok()?;
    let sig_bytes = BASE64.decode(&msg.signature).ok()?;
    let sig_arr: [u8; 64] = sig_bytes.as_slice().try_into().ok()?;
    let sig = Signature::from_bytes(&sig_arr);
    let payload_json = serde_json::to_vec(&msg.payload).ok()?;
    vk.verify(&payload_json, &sig).ok()?;
    Some(vk)
}

fn verify_message_signature(msg: &MeshMessage, vk: VerifyingKey) -> bool {
    let Ok(sig_bytes) = BASE64.decode(&msg.signature) else {
        return false;
    };
    let Ok(sig_arr) = sig_bytes.as_slice().try_into() else {
        return false;
    };
    let sig = Signature::from_bytes(&sig_arr);
    let Ok(payload_json) = serde_json::to_vec(&msg.payload) else {
        return false;
    };
    vk.verify(&payload_json, &sig).is_ok()
}

fn send_message(stream: &mut TcpStream, msg: &MeshMessage) -> std::io::Result<()> {
    let buf = serde_json::to_vec(msg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let len = buf.len() as u32;
    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(&buf)?;
    stream.flush()?;
    Ok(())
}

fn recv_message(stream: &mut TcpStream) -> std::io::Result<Option<MeshMessage>> {
    let mut len_buf = [0u8; 4];
    match stream.read_exact(&mut len_buf) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > 10 * 1024 * 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf)?;
    let msg = serde_json::from_slice(&buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(Some(msg))
}

// ─── CRDT Registry ────────────────────────────────────────────────────────────

pub struct CrdtRegistry {
    state: Mutex<HashMap<String, LwwValue>>,
}

impl CrdtRegistry {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(HashMap::new()),
        }
    }

    pub fn set(&self, key: &str, value: Value, device_id: &str) {
        let ts = now_secs();
        let mut state = self.state.lock().unwrap();
        state.insert(
            key.to_string(),
            LwwValue {
                value,
                timestamp: ts,
                device_id: device_id.to_string(),
            },
        );
    }

    pub fn get(&self, key: &str) -> Option<LwwValue> {
        self.state.lock().unwrap().get(key).cloned()
    }

    pub fn merge(&self, key: &str, incoming: LwwValue) {
        let mut state = self.state.lock().unwrap();
        if let Some(existing) = state.get(key) {
            if incoming.timestamp > existing.timestamp
                || (incoming.timestamp == existing.timestamp
                    && incoming.device_id > existing.device_id)
            {
                state.insert(key.to_string(), incoming);
            }
        } else {
            state.insert(key.to_string(), incoming);
        }
    }

    pub fn snapshot(&self) -> HashMap<String, LwwValue> {
        self.state.lock().unwrap().clone()
    }
}

// ─── Capability Share ─────────────────────────────────────────────────────────

pub struct CapabilityShare;

impl CapabilityShare {
    pub fn shared_capabilities() -> Vec<(&'static str, &'static str)> {
        vec![
            ("camera.capture", "Capture photo or video from device camera"),
            (
                "microphone.record",
                "Record audio from device microphone",
            ),
            ("display.mirror", "Mirror device display"),
        ]
    }

    pub fn capability_to_bus_topic(capability: &str) -> Option<&'static str> {
        match capability {
            "camera.capture" => Some("camera.capture"),
            "microphone.record" => Some("microphone.record"),
            "display.mirror" => Some("display.mirror"),
            _ => None,
        }
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
