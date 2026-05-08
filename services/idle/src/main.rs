use log::info;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();
    log::info!("[aura-idle] Starting...");

    let dim_secs = std::env::var("AURA_IDLE_DIM_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(120u64);
    let lock_secs = std::env::var("AURA_IDLE_LOCK_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300u64);
    let suspend_secs = std::env::var("AURA_IDLE_SUSPEND_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(600u64);

    let state = Arc::new(Mutex::new(IdleState::new(dim_secs, lock_secs, suspend_secs)));

    // Bus subscriber for activity notifications
    let state_clone = state.clone();
    thread::spawn(move || {
        subscribe_bus(state_clone);
    });

    // Idle check loop
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-idle] Shutting down");
            break;
        }

        thread::sleep(Duration::from_secs(5));
        let mut s = state.lock().unwrap();
        s.check_idle();
    }
}

#[derive(Debug, Clone, PartialEq)]
enum IdleStage {
    Active,
    Dim,       // Screen dimming
    Lock,      // Screen lock
    Suspend,   // System suspend
}

struct IdleState {
    last_activity: Instant,
    stage: IdleStage,
    dim_after_secs: u64,
    lock_after_secs: u64,
    suspend_after_secs: u64,
    locked: bool,
    brightness_before_dim: Option<f32>,
}

impl IdleState {
    fn new(dim_after_secs: u64, lock_after_secs: u64, suspend_after_secs: u64) -> Self {
        Self {
            last_activity: Instant::now(),
            stage: IdleStage::Active,
            dim_after_secs,
            lock_after_secs,
            suspend_after_secs,
            locked: false,
            brightness_before_dim: None,
        }
    }

    fn activity(&mut self) {
        log::debug!("User activity detected");
        let was_idle = !matches!(self.stage, IdleStage::Active);
        self.last_activity = Instant::now();

        if was_idle {
            info!("User activity detected — restoring screen");
            self.stage = IdleStage::Active;

            // Restore brightness if we dimmed
            if let Some(bright) = self.brightness_before_dim.take() {
                let _ = publish_bus("display.set_brightness", &serde_json::json!({
                    "level": bright,
                }));
            }

            // Unlock if locked
            if self.locked {
                self.locked = false;
                let _ = publish_bus("session.unlock", &serde_json::Value::Null);
            }

            let _ = publish_bus("idle.state", &serde_json::json!({"state": "active"}));
        }
    }

    fn check_idle(&mut self) {
        let idle_secs = self.last_activity.elapsed().as_secs();
        log::debug!("Idle check: {}s, stage={:?}", idle_secs, self.stage);

        match self.stage {
            IdleStage::Active if idle_secs >= self.dim_after_secs => {
                info!("Idle: dimming screen");
                self.stage = IdleStage::Dim;
                self.brightness_before_dim = Some(0.8); // assume default
                let _ = publish_bus("display.set_brightness", &serde_json::json!({
                    "level": 0.1,
                }));
                let _ = publish_bus("idle.state", &serde_json::json!({"state": "dim"}));
            }
            IdleStage::Dim if idle_secs >= self.lock_after_secs => {
                info!("Idle: locking screen");
                self.stage = IdleStage::Lock;
                self.locked = true;
                let _ = publish_bus("session.lock", &serde_json::Value::Null);
                let _ = publish_bus("idle.state", &serde_json::json!({"state": "locked"}));
            }
            IdleStage::Lock if idle_secs >= self.suspend_after_secs => {
                info!("Idle: suspending system");
                self.stage = IdleStage::Suspend;
                let _ = publish_bus("power.suspend", &serde_json::Value::Null);
                let _ = publish_bus("idle.state", &serde_json::json!({"state": "suspend"}));
            }
            _ => {}
        }
    }

    fn configure(&mut self, dim: u64, lock: u64, suspend: u64) {
        self.dim_after_secs = dim;
        self.lock_after_secs = lock;
        self.suspend_after_secs = suspend;
        info!("Idle config: dim={}s, lock={}s, suspend={}s", dim, lock, suspend);
    }
}

fn subscribe_bus(state: Arc<Mutex<IdleState>>) {
    match std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        Ok(stream) => {
            info!("Connected to bus");
            use std::io::{BufRead, Write};
            let mut reader = std::io::BufReader::new(&stream);
            let mut line = String::new();

            let sub = serde_json::json!({"subscribe": ["shell.*", "input.*", "idle.*"]});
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

fn handle_message(msg: &serde_json::Value, state: &Arc<Mutex<IdleState>>) {
    let topic = msg.get("topic").and_then(|v| v.as_str());
    let data = msg.get("data").cloned().unwrap_or(serde_json::Value::Null);

    if let Some(t) = topic {
        log::debug!("Bus message received: {}", t);
    }

    match topic {
        Some("shell.input") | Some("input.mouse") | Some("input.keyboard") => {
            let mut s = state.lock().unwrap();
            s.activity();
        }
        Some("idle.configure") => {
            let dim = data.get("dim_after_secs").and_then(|v| v.as_u64()).unwrap_or(120);
            let lock = data.get("lock_after_secs").and_then(|v| v.as_u64()).unwrap_or(300);
            let suspend = data.get("suspend_after_secs").and_then(|v| v.as_u64()).unwrap_or(600);
            let mut s = state.lock().unwrap();
            s.configure(dim, lock, suspend);
        }
        Some("idle.status") => {
            let s = state.lock().unwrap();
            let idle_secs = s.last_activity.elapsed().as_secs();
            let _ = publish_reply(msg, &serde_json::json!({
                "state": format!("{:?}", s.stage).to_lowercase(),
                "idle_seconds": idle_secs,
                "locked": s.locked,
            }));
        }
        _ => {}
    }
}

fn publish_reply(_msg: &serde_json::Value, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let reply = serde_json::json!({"topic": "idle.reply", "data": data});
        writeln!(&stream, "{}", reply)?;
    }
    Ok(())
}

fn publish_bus(topic: &str, data: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(stream) = std::os::unix::net::UnixStream::connect("/run/auraos/bus.sock") {
        use std::io::Write;
        let msg = serde_json::json!({"topic": topic, "data": data});
        writeln!(&stream, "{}", msg)?;
    }
    Ok(())
}
