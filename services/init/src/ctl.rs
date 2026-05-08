//! aura-initctl — CLI control tool for AuraOS services
//!
//! Commands:
//!   initctl start <service>    Start a service
//!   initctl stop <service>     Stop a service (SIGTERM, then SIGKILL)
//!   initctl restart <service>  Restart a service
//!   initctl status [service]   Show status of all or one service
//!   initctl list               List all configured services
//!   initctl logs <service>     Tail service logs
//!   initctl reload             Reload service definitions from TOML
//!   initctl switch <runlevel>  Switch runlevel
//!   initctl shutdown           Shut down the system
//!   initctl reboot             Reboot the system

use clap::{Parser, Subcommand};
use std::path::Path;
use crate::runlevel::Runlevel;
use crate::service::ServiceConfig;

#[derive(Parser)]
#[command(name = "aura-initctl")]
#[command(about = "Control AuraOS services")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start a service
    Start { name: String },
    /// Stop a service
    Stop { name: String },
    /// Restart a service
    Restart { name: String },
    /// Show service status
    Status { name: Option<String> },
    /// List all services
    List,
    /// Tail service logs
    Logs { name: String, #[arg(short, long, default_value = "50")] lines: usize },
    /// Reload service definitions
    Reload,
    /// Switch runlevel
    Switch { runlevel: String },
    /// Shut down the system
    Shutdown,
    /// Reboot the system
    Reboot,
}

pub fn run() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::Start { name } => cmd_start(&name),
        Commands::Stop { name } => cmd_stop(&name),
        Commands::Restart { name } => cmd_restart(&name),
        Commands::Status { name } => cmd_status(name.as_deref()),
        Commands::List => cmd_list(),
        Commands::Logs { name, lines } => cmd_logs(&name, lines),
        Commands::Reload => cmd_reload(),
        Commands::Switch { runlevel } => cmd_switch(&runlevel),
        Commands::Shutdown => cmd_shutdown(),
        Commands::Reboot => cmd_reboot(),
    }
}

fn find_pid(name: &str) -> Option<u32> {
    let output = std::process::Command::new("pgrep")
        .args(["-f", &format!("^/opt/auraos/bin/{name}")])
        .output()
        .ok()?;
    if output.status.success() {
        String::from_utf8_lossy(&output.stdout).lines().next()?.trim().parse().ok()
    } else {
        None
    }
}

fn send_initctl_command(cmd: &str) -> Result<String, String> {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    let mut stream = UnixStream::connect("/run/auraos/initctl.sock")
        .map_err(|e| format!("Cannot connect to init: {e}. Is aura-init running?"))?;
    stream.write_all(cmd.as_bytes()).map_err(|e| e.to_string())?;
    stream.shutdown(std::net::Shutdown::Write).ok();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).ok();
    Ok(resp)
}

fn cmd_start(name: &str) {
    if let Err(e) = send_initctl_command(&format!("start {name}\n")) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Start command sent for {name}");
}

fn cmd_stop(name: &str) {
    if let Err(e) = send_initctl_command(&format!("stop {name}\n")) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Stop command sent for {name}");
}

fn cmd_restart(name: &str) {
    if let Err(e) = send_initctl_command(&format!("restart {name}\n")) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Restart command sent for {name}");
}

fn cmd_status(filter: Option<&str>) {
    // Try to read from init's status file first
    let status_path = Path::new("/run/auraos/init-state.json");
    if status_path.exists() {
        if let Ok(text) = std::fs::read_to_string(status_path) {
            if let Ok(state) = serde_json::from_str::<serde_json::Value>(&text) {
                print_status_from_json(&state, filter);
                return;
            }
        }
    }

    // Fallback: scan service definitions and pgrep
    let dir = Path::new("/opt/auraos/services");
    if !dir.exists() {
        println!("No service directory found");
        return;
    }

    println!("{:<20} {:>8} {:>12} {:>10} {}", "SERVICE", "PID", "STATE", "UPTIME", "DESCRIPTION");
    println!("{}", "─".repeat(80));

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            log::error!("Failed to read service directory: {}", e);
            return;
        }
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }

        let cfg = match ServiceConfig::from_toml(&p) {
            Ok(c) => c,
            Err(_) => continue,
        };

        if let Some(f) = filter {
            if cfg.name != f {
                continue;
            }
        }

        let (pid, state, uptime) = match find_pid(&cfg.name) {
            Some(p) => (format!("{p}"), "running".to_string(), "-".to_string()),
            None => ("-".to_string(), "stopped".to_string(), "-".to_string()),
        };

        let crit = if cfg.critical { "*" } else { " " };
        println!("{:<20} {:>8} {:>12} {:>10} {crit} {}",
            cfg.name, pid, state, uptime, cfg.description);
    }
}

fn print_status_from_json(state: &serde_json::Value, filter: Option<&str>) {
    println!("{:<20} {:>8} {:>12} {:>10} {:>8} {}", "SERVICE", "PID", "STATE", "UPTIME", "RESTARTS", "DESCRIPTION");
    println!("{}", "─".repeat(90));

    if let Some(services) = state.get("services").and_then(|v| v.as_array()) {
        for svc in services {
            let name = svc.get("name").and_then(|v| v.as_str()).unwrap_or("?");
            if let Some(f) = filter {
                if name != f {
                    continue;
                }
            }
            let pid = svc.get("pid").and_then(|v| v.as_u64()).map(|p| format!("{p}")).unwrap_or_else(|| "-".to_string());
            let state_str = svc.get("state").and_then(|v| v.as_str()).unwrap_or("unknown");
            let uptime = svc.get("uptime_secs").and_then(|v| v.as_u64()).map(|u| format!("{}s", u)).unwrap_or_else(|| "-".to_string());
            let restarts = svc.get("restart_count").and_then(|v| v.as_u64()).map(|r| format!("{r}")).unwrap_or_else(|| "-".to_string());
            let desc = svc.get("description").and_then(|v| v.as_str()).unwrap_or("");
            let crit = svc.get("critical").and_then(|v| v.as_bool()).map(|c| if c { "*" } else { " " }).unwrap_or(" ");
            println!("{:<20} {:>8} {:>12} {:>10} {:>8} {crit} {}", name, pid, state_str, uptime, restarts, desc);
        }
    }

    if let Some(summary) = state.get("summary") {
        let total = summary.get("total").and_then(|v| v.as_u64()).unwrap_or(0);
        let running = summary.get("running").and_then(|v| v.as_u64()).unwrap_or(0);
        let failed = summary.get("failed").and_then(|v| v.as_u64()).unwrap_or(0);
        println!("{}", "─".repeat(90));
        println!("Total: {total} | Running: {running} | Failed: {failed}");
    }
}

fn cmd_list() {
    cmd_status(None);
}

fn cmd_logs(name: &str, lines: usize) {
    let log_path = std::path::PathBuf::from("/var/log/auraos").join(format!("{name}.log"));
    if !log_path.exists() {
        println!("No log file for '{name}'");
        return;
    }

    let output = std::process::Command::new("tail")
        .args(["-n", &lines.to_string(), log_path.to_str().unwrap()])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            print!("{}", String::from_utf8_lossy(&out.stdout));
        }
        _ => {
            eprintln!("Failed to read logs for '{name}'");
        }
    }
}

fn cmd_reload() {
    println!("Reloading service definitions from /opt/auraos/services/...");
    let dir = Path::new("/opt/auraos/services");
    if !dir.exists() {
        println!("  No service directory found");
        return;
    }

    let mut count = 0;
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            log::error!("Failed to read service directory: {}", e);
            return;
        }
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("toml") {
            if ServiceConfig::from_toml(&p).is_ok() {
                count += 1;
            }
        }
    }
    println!("  {count} service definitions validated");
}

fn cmd_switch(runlevel_str: &str) {
    let runlevel: Runlevel = match runlevel_str.parse() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = send_initctl_command(&format!("switch {}\n", runlevel)) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Runlevel switch command sent: {runlevel}");
}

fn cmd_shutdown() {
    if let Err(e) = send_initctl_command("shutdown\n") {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Shutdown command sent");
}

fn cmd_reboot() {
    if let Err(e) = send_initctl_command("reboot\n") {
        eprintln!("{e}");
        std::process::exit(1);
    }
    println!("Reboot command sent");
}

// ---------------------------------------------------------------------------
// CtlServer — runs inside aura-init, handles commands from aura-initctl
// ---------------------------------------------------------------------------

use crate::supervisor::Supervisor;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};

pub struct CtlServer {
    supervisor: Arc<Mutex<Supervisor>>,
}

impl CtlServer {
    pub fn new(supervisor: Arc<Mutex<Supervisor>>) -> Self {
        Self { supervisor }
    }

    pub fn start(&self) -> std::io::Result<()> {
        let socket_path = "/run/auraos/initctl.sock";
        let path = std::path::Path::new(socket_path);
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let listener = UnixListener::bind(socket_path)?;
        listener.set_nonblocking(true)?;
        log::info!("CtlServer listening on {socket_path}");

        let sup = Arc::clone(&self.supervisor);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => {
                        let sup = Arc::clone(&sup);
                        std::thread::spawn(move || {
                            handle_client(stream, sup);
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                    Err(e) => {
                        log::error!("CtlServer accept error: {e}");
                    }
                }
            }
        });

        Ok(())
    }

    pub fn write_status_file(&self) -> std::io::Result<()> {
        let path = "/run/auraos/init-state.json";
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let sup = self.supervisor.lock().unwrap();
        let statuses = sup.service_statuses();
        let summary = sup.status();

        let json = serde_json::json!({
            "services": statuses.iter().map(|s| {
                serde_json::json!({
                    "name": s.name,
                    "state": format!("{:?}", s.state).to_lowercase(),
                    "pid": s.pid,
                    "uptime_secs": s.uptime_secs,
                    "restart_count": s.restart_count,
                    "consecutive_failures": s.consecutive_failures,
                    "critical": s.critical,
                })
            }).collect::<Vec<_>>(),
            "summary": {
                "total": summary.total,
                "running": summary.running,
                "failed": summary.failed,
                "stopped": summary.stopped,
            },
            "runlevel": format!("{:?}", sup.runlevel()).to_lowercase(),
        });

        std::fs::write(path, serde_json::to_string_pretty(&json).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, e)
        })?)?;
        Ok(())
    }
}

fn handle_client(mut stream: UnixStream, supervisor: Arc<Mutex<Supervisor>>) {
    let reader = BufReader::new(&stream);
    let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
    for line in lines {
        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let response = match parts[0] {
            "start" if parts.len() == 2 => {
                let name = parts[1];
                let mut sup = supervisor.lock().unwrap();
                match sup.start_service_with_deps(name) {
                    Ok(_) => format!("OK: {name} started\n"),
                    Err(e) => format!("ERR: {e}\n"),
                }
            }
            "stop" if parts.len() == 2 => {
                let name = parts[1];
                let mut sup = supervisor.lock().unwrap();
                match sup.stop_service(name) {
                    Ok(_) => format!("OK: {name} stopped\n"),
                    Err(e) => format!("ERR: {e}\n"),
                }
            }
            "restart" if parts.len() == 2 => {
                let name = parts[1];
                let mut sup = supervisor.lock().unwrap();
                let _ = sup.stop_service(name);
                std::thread::sleep(std::time::Duration::from_millis(200));
                match sup.start_service_with_deps(name) {
                    Ok(_) => format!("OK: {name} restarted\n"),
                    Err(e) => format!("ERR: {e}\n"),
                }
            }
            "switch" if parts.len() == 2 => {
                let rl: Runlevel = parts[1].parse().unwrap_or(Runlevel::Default);
                let mut sup = supervisor.lock().unwrap();
                sup.set_runlevel(rl.clone());
                format!("OK: switched to {rl}\n")
            }
            "shutdown" => {
                crate::signal::SHUTDOWN_REQUESTED.store(true, std::sync::atomic::Ordering::SeqCst);
                "OK: shutdown requested\n".to_string()
            }
            "reboot" => {
                crate::signal::REBOOT_REQUESTED.store(true, std::sync::atomic::Ordering::SeqCst);
                "OK: reboot requested\n".to_string()
            }
            _ => "ERR: unknown command\n".to_string(),
        };

        let _ = stream.write_all(response.as_bytes());
    }
}
