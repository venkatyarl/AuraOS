use chrono::Utc;
use log::info;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-notifications] Starting...");

    let state = Arc::new(Mutex::new(NotificationState::new()));

    // Bus subscriber thread
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Expiration thread
    let state_clone = state.clone();
    thread::spawn(move || {
        expire_loop(state_clone);
    });

    // Keep alive
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-notifications] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(60));
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Notification {
    id: u64,
    app_id: String,
    title: String,
    body: String,
    urgency: Urgency,
    icon: Option<String>,
    actions: Vec<String>,
    timestamp: chrono::DateTime<Utc>,
    expires_at: Option<chrono::DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy)]
enum Urgency { Low, Normal, Critical }

struct NotificationState {
    notifications: VecDeque<Notification>,
    next_id: u64,
    max_history: usize,
}

impl NotificationState {
    fn new() -> Self {
        Self { notifications: VecDeque::new(), next_id: 1, max_history: 50 }
    }

    fn add(&mut self, app_id: &str, title: &str, body: &str, urgency: Urgency) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let notif = Notification {
            id,
            app_id: app_id.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            urgency,
            icon: None,
            actions: vec![],
            timestamp: Utc::now(),
            expires_at: Some(Utc::now() + chrono::Duration::seconds(match urgency {
                Urgency::Low => 10,
                Urgency::Normal => 30,
                Urgency::Critical => 0, // persistent
            })),
        };

        info!("Notification #{} [{}]: {} — {}", id, app_id, title, body);
        self.notifications.push_back(notif);

        // Trim history
        while self.notifications.len() > self.max_history {
            self.notifications.pop_front();
        }

        id
    }

    fn dismiss(&mut self, id: u64) -> bool {
        let before = self.notifications.len();
        self.notifications.retain(|n| n.id != id);
        let dismissed = self.notifications.len() < before;
        if dismissed {
            log::info!("Notification #{} dismissed", id);
        } else {
            log::warn!("Dismiss failed: notification #{} not found", id);
        }
        dismissed
    }

    fn dismiss_all(&mut self, app_id: Option<&str>) {
        if let Some(app) = app_id {
            log::info!("Dismissing all notifications for app: {}", app);
            self.notifications.retain(|n| n.app_id != app);
        } else {
            log::info!("Dismissing all notifications");
            self.notifications.clear();
        }
    }

    fn list_json(&self) -> serde_json::Value {
        serde_json::json!({
            "notifications": self.notifications.iter().rev().map(|n| serde_json::json!({
                "id": n.id,
                "app_id": n.app_id,
                "title": n.title,
                "body": n.body,
                "urgency": format!("{:?}", n.urgency).to_lowercase(),
                "timestamp": n.timestamp.to_rfc3339(),
            })).collect::<Vec<_>>(),
            "count": self.notifications.len(),
        })
    }

    fn expire_old(&mut self) {
        let now = Utc::now();
        self.notifications.retain(|n| {
            match n.expires_at {
                Some(exp) => exp > now || matches!(n.urgency, Urgency::Critical),
                None => true,
            }
        });
    }
}

fn subscribe_bus(state: Arc<Mutex<NotificationState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["notification.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<NotificationState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("notification.show") => {
            let app_id = data.get("app_id").and_then(|v| v.as_str()).unwrap_or("unknown");
            let title = data.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let body = data.get("body").and_then(|v| v.as_str()).unwrap_or("");
            let urgency = data.get("urgency").and_then(|v| v.as_str()).map(|s| match s {
                "critical" => Urgency::Critical,
                "low" => Urgency::Low,
                _ => Urgency::Normal,
            }).unwrap_or(Urgency::Normal);

            let mut s = state.lock().unwrap();
            let id = s.add(app_id, title, body, urgency);
            let _ = publish_reply(msg, &serde_json::json!({"id": id}));
        }
        Some("notification.dismiss") => {
            if let Some(id) = data.get("id").and_then(|v| v.as_u64()) {
                let mut s = state.lock().unwrap();
                s.dismiss(id);
            }
        }
        Some("notification.dismiss_all") => {
            let app_id = data.get("app_id").and_then(|v| v.as_str());
            let mut s = state.lock().unwrap();
            s.dismiss_all(app_id);
        }
        Some("notification.list") => {
            let s = state.lock().unwrap();
            let json = s.list_json();
            let _ = publish_reply(msg, &json);
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({
            "topic": "notification.reply",
            "data": data,
        });
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}

fn expire_loop(state: Arc<Mutex<NotificationState>>) {
    loop {
        thread::sleep(Duration::from_secs(10));
        let mut s = state.lock().unwrap();
        let before = s.notifications.len();
        s.expire_old();
        if s.notifications.len() != before {
            info!("Expired {} notifications", before - s.notifications.len());
        }
    }
}
