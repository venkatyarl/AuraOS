//! AuraOS Terminal App — TUI entry point

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

struct TerminalApp {
    cwd: PathBuf,
    scrollback: Vec<String>,
    max_lines: usize,
    input: String,
    size: (u16, u16),
}

impl TerminalApp {
    fn new() -> Self {
        Self {
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
            scrollback: Vec::new(),
            max_lines: 1000,
            input: String::new(),
            size: crossterm::terminal::size().unwrap_or((80, 24)),
        }
    }

    fn push_line(&mut self, line: String) {
        self.scrollback.push(line);
        if self.scrollback.len() > self.max_lines {
            self.scrollback.remove(0);
        }
    }
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    let shell = std::env::var("AURA_TERMINAL_SHELL").unwrap_or_else(|_| "aura-sh".into());
    let mut bus = OptionalBusClient::connect("aura-terminal");
    bus.subscribe("terminal.run_command");
    bus.subscribe("terminal.clear");
    bus.subscribe("terminal.resize");

    let (tx, rx) = channel::<String>();
    let app = TerminalApp::new();

    let has_tty = io::stdout().is_terminal();
    if !has_tty {
        run_headless(app, bus, tx, rx);
    } else {
        run_tui(app, bus, tx, rx, shell);
    }
}

fn run_headless(mut app: TerminalApp, mut bus: OptionalBusClient, tx: Sender<String>, rx: Receiver<String>) {
    loop {
        if aura_bus::signals::shutdown_requested() {
            log::info!("[aura-terminal] SIGTERM received — shutting down");
            break;
        }
        process_bus(&mut app, &mut bus, &tx);
        while let Ok(line) = rx.try_recv() {
            if let Some(code_str) = line.strip_prefix("::exit:") {
                if let Ok(code) = code_str.parse::<i32>() {
                    bus.publish("terminal.exited", serde_json::json!({ "code": code }));
                }
            } else {
                bus.publish("terminal.output", serde_json::json!({ "line": line }));
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn run_tui(mut app: TerminalApp, mut bus: OptionalBusClient, tx: Sender<String>, rx: Receiver<String>, shell: String) {
    let mut stdout = io::stdout();
    enable_raw_mode().ok();

    let mut dirty = true;

    let result = loop {
        if aura_bus::signals::shutdown_requested() {
            break Ok(());
        }

        process_bus(&mut app, &mut bus, &tx);

        while let Ok(line) = rx.try_recv() {
            if let Some(code_str) = line.strip_prefix("::exit:") {
                if let Ok(code) = code_str.parse::<i32>() {
                    bus.publish("terminal.exited", serde_json::json!({ "code": code }));
                }
            } else {
                app.push_line(line.clone());
                bus.publish("terminal.output", serde_json::json!({ "line": line }));
            }
            dirty = true;
        }

        if event::poll(Duration::from_millis(50)).unwrap_or(false) {
            match event::read() {
                Ok(Event::Key(key)) => {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char(c) => {
                                if key.modifiers.contains(KeyModifiers::CONTROL) && (c == 'c' || c == 'd') {
                                    break Ok(());
                                }
                                app.input.push(c);
                                dirty = true;
                            }
                            KeyCode::Backspace => {
                                app.input.pop();
                                dirty = true;
                            }
                            KeyCode::Enter => {
                                let cmd = app.input.clone();
                                app.input.clear();
                                if !cmd.is_empty() {
                                    app.push_line(format!("aura> {}", cmd));
                                    if cmd.starts_with("cd ") {
                                        let dir = cmd[3..].trim();
                                        let new_dir = if dir.starts_with('/') {
                                            PathBuf::from(dir)
                                        } else {
                                            app.cwd.join(dir)
                                        };
                                        if let Ok(canonical) = new_dir.canonicalize() {
                                            if canonical.is_dir() {
                                                app.cwd = canonical;
                                            } else {
                                                app.push_line(format!("aura-terminal: not a directory: {}", dir));
                                            }
                                        } else {
                                            app.push_line(format!("aura-terminal: no such file or directory: {}", dir));
                                        }
                                    } else {
                                        spawn_command(&cmd, &shell, &app.cwd, &tx);
                                    }
                                }
                                dirty = true;
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Event::Resize(cols, rows)) => {
                    app.size = (cols, rows);
                    dirty = true;
                }
                _ => {}
            }
        }

        if dirty {
            if let Err(e) = draw(&mut stdout, &app) {
                log::error!("Draw error: {}", e);
                break Err(e);
            }
            dirty = false;
        }
    };

    disable_raw_mode().ok();
    if let Err(e) = result {
        log::error!("[aura-terminal] TUI error: {}", e);
    }
}

fn draw(stdout: &mut io::Stdout, app: &TerminalApp) -> io::Result<()> {
    let (_cols, rows) = app.size;
    let prompt_rows = 1usize;
    let visible_rows = (rows as usize).saturating_sub(prompt_rows);

    queue!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;

    let start = app.scrollback.len().saturating_sub(visible_rows);
    for line in &app.scrollback[start..] {
        stdout.write_all(b"\x1b[0m")?;
        stdout.write_all(line.as_bytes())?;
        stdout.write_all(b"\r\n")?;
    }

    queue!(stdout, MoveTo(0, rows.saturating_sub(1)))?;
    stdout.write_all(b"\x1b[0m")?;
    stdout.write_all(b"aura> ")?;
    stdout.write_all(app.input.as_bytes())?;

    stdout.flush()?;
    Ok(())
}

fn spawn_command(cmd: &str, shell: &str, cwd: &PathBuf, tx: &Sender<String>) {
    let shell = shell.to_string();
    let cmd = cmd.to_string();
    let cwd = cwd.clone();
    let tx = tx.clone();
    std::thread::spawn(move || {
        let output = std::process::Command::new(&shell)
            .arg("-c")
            .arg(&cmd)
            .current_dir(&cwd)
            .output();
        match output {
            Ok(out) => {
                let code = out.status.code().unwrap_or(-1);
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let _ = tx.send(line.to_string());
                }
                for line in String::from_utf8_lossy(&out.stderr).lines() {
                    let _ = tx.send(line.to_string());
                }
                let _ = tx.send(format!("::exit:{}", code));
            }
            Err(e) => {
                let _ = tx.send(format!("aura-terminal: error: {}", e));
                let _ = tx.send("::exit:-1".to_string());
            }
        }
    });
}

fn process_bus(app: &mut TerminalApp, bus: &mut OptionalBusClient, tx: &Sender<String>) {
    for msg in bus.drain() {
        if msg.op != BusOp::Event && msg.op != BusOp::Req {
            continue;
        }
        match msg.topic.as_deref() {
            Some("terminal.run_command") => {
                if let Some(ref payload) = msg.payload {
                    if let Some(cmd) = payload.get("command").and_then(|v| v.as_str()) {
                        app.push_line(format!("aura> {}", cmd));
                        spawn_command(cmd, "aura-sh", &app.cwd, tx);
                    }
                }
            }
            Some("terminal.clear") => {
                app.scrollback.clear();
            }
            Some("terminal.resize") => {
                if let Some(ref payload) = msg.payload {
                    if let (Some(r), Some(c)) = (
                        payload.get("rows").and_then(|v| v.as_u64()),
                        payload.get("cols").and_then(|v| v.as_u64()),
                    ) {
                        app.size = (c as u16, r as u16);
                    }
                }
            }
            _ => {}
        }
    }
}
