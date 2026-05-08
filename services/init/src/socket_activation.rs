//! Socket activation for AuraOS init
//!
//! Services can declare `socket_activation = true` in their `service.toml`.
//! Init creates the listening socket before starting the service.
//! When the first connection arrives, the service is started.
//!
//! AuraOS bus socket at `/run/auraos/bus.sock` is socket-activated.

use std::collections::HashMap;
use std::os::fd::AsRawFd;
use std::path::Path;

pub struct SocketActivation {
    /// Map from service name to the listening Unix socket path.
    pub sockets: HashMap<String, String>,
    /// Map from service name to the bound listener (kept alive so the socket stays open).
    listeners: HashMap<String, std::os::unix::net::UnixListener>,
}

impl SocketActivation {
    pub fn new() -> Self {
        Self {
            sockets: HashMap::new(),
            listeners: HashMap::new(),
        }
    }

    /// Register a socket-activated service.
    pub fn register(&mut self, service_name: &str, socket_path: &str) -> std::io::Result<()> {
        let path = Path::new(socket_path);
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let listener = std::os::unix::net::UnixListener::bind(socket_path)?;
        listener.set_nonblocking(true)?;
        self.sockets.insert(service_name.to_string(), socket_path.to_string());
        self.listeners.insert(service_name.to_string(), listener);
        log::info!("Socket activation: bound {} for service {}", socket_path, service_name);
        Ok(())
    }

    /// Check if any socket has an incoming connection, returning the service name if so.
    pub fn check_incoming(&self) -> Option<String> {
        for (name, listener) in &self.listeners {
            match listener.accept() {
                Ok(_) => {
                    log::info!("Socket activation: incoming connection on {}", name);
                    return Some(name.clone());
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => {
                    log::debug!("Socket activation accept error for {}: {}", name, e);
                }
            }
        }
        None
    }

    /// Get the raw FD for a service's listening socket, if any.
    pub fn get_fd(&self, service_name: &str) -> Option<i32> {
        self.listeners.get(service_name).map(|l| l.as_raw_fd())
    }

    /// Return true if the service is socket-activated.
    pub fn is_socket_activated(&self, service_name: &str) -> bool {
        self.sockets.contains_key(service_name)
    }

    /// Clean up a socket for a service.
    pub fn remove(&mut self, service_name: &str) {
        if let Some(path) = self.sockets.remove(service_name) {
            let _ = std::fs::remove_file(&path);
        }
        self.listeners.remove(service_name);
    }
}

impl Default for SocketActivation {
    fn default() -> Self {
        Self::new()
    }
}
