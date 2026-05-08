use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-clipboard] Starting...");

    let state = Arc::new(Mutex::new(ClipboardState::new()));

    // Bus subscriber
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Expiration loop
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-clipboard] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(30));
        let mut s = state.lock().unwrap();
        s.expire_old();
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum ClipboardData {
    Text(String),
    Image { width: u32, height: u32, data_b64: String },
    FileList(Vec<String>),
}

#[derive(Clone)]
struct ClipboardEntry {
    data: ClipboardData,
    source_app: String,
    timestamp: Instant,
    expires_after: Duration,
}

struct ClipboardState {
    current: Option<ClipboardEntry>,
    history: Vec<ClipboardEntry>,
    max_history: usize,
}

impl ClipboardState {
    fn new() -> Self {
        Self { current: None, history: vec![], max_history: 20 }
    }

    fn set(&mut self, data: ClipboardData, source_app: &str) {
        let entry = ClipboardEntry {
            data: data.clone(),
            source_app: source_app.to_string(),
            timestamp: Instant::now(),
            expires_after: Duration::from_secs(3600), // 1 hour
        };

        log::debug!("Clipboard set from {}: type={}", source_app, data_type(&data));
        info!("Clipboard set from {}: {:?}", source_app, data_type(&data));
        self.current = Some(entry.clone());
        self.history.push(entry);

        while self.history.len() > self.max_history {
            self.history.remove(0);
        }
    }

    #[allow(dead_code)]
    fn get(&self) -> Option<ClipboardData> {
        self.current.as_ref().map(|e| e.data.clone())
    }

    fn clear(&mut self) {
        log::debug!("Clipboard cleared");
        info!("Clipboard cleared");
        self.current = None;
    }

    fn expire_old(&mut self) {
        let now = Instant::now();
        self.history.retain(|e| now.duration_since(e.timestamp) < e.expires_after);
        if let Some(ref current) = self.current {
            if now.duration_since(current.timestamp) >= current.expires_after {
                self.current = None;
            }
        }
    }

    fn get_text(&self) -> Option<String> {
        match &self.current {
            Some(entry) => match &entry.data {
                ClipboardData::Text(t) => Some(t.clone()),
                _ => None,
            },
            None => None,
        }
    }

    fn to_json(&self) -> serde_json::Value {
        let current = self.current.as_ref().map(|e| serde_json::json!({
            "type": data_type(&e.data),
            "source_app": e.source_app,
            "text_preview": match &e.data {
                ClipboardData::Text(t) => Some(t.chars().take(100).collect::<String>()),
                _ => None,
            },
        }));

        serde_json::json!({
            "has_content": self.current.is_some(),
            "current": current,
            "history_count": self.history.len(),
        })
    }
}

fn data_type(data: &ClipboardData) -> &'static str {
    match data {
        ClipboardData::Text(_) => "text",
        ClipboardData::Image { .. } => "image",
        ClipboardData::FileList(_) => "files",
    }
}

fn subscribe_bus(state: Arc<Mutex<ClipboardState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["clipboard.*"]});
            let _ = writeln!(&stream, "{}", sub);

            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) {
                            handle_message(&msg, &state);
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        Err(_) => log::warn!("Bus not available, running standalone"),
    }
}

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<ClipboardState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("clipboard.set_text") => {
            if let (Some(text), Some(app)) = (
                data.get("text").and_then(|v| v.as_str()),
                data.get("source_app").and_then(|v| v.as_str()),
            ) {
                let mut s = state.lock().unwrap();
                s.set(ClipboardData::Text(text.to_string()), app);
            }
        }
        Some("clipboard.get_text") => {
            let s = state.lock().unwrap();
            let text = s.get_text().unwrap_or_default();
            let _ = publish_reply(msg, &serde_json::json!({"text": text, "has_content": !text.is_empty()}));
        }
        Some("clipboard.get") => {
            let s = state.lock().unwrap();
            let json = s.to_json();
            let _ = publish_reply(msg, &json);
        }
        Some("clipboard.clear") => {
            let mut s = state.lock().unwrap();
            s.clear();
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({
            "topic": "clipboard.reply",
            "data": data,
        });
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}
