//! AuraOS Terminal App Library
//!
//! Provides the terminal application types and helpers used by the `aura-terminal`
//! binary. The terminal is both a standalone TUI app and a library that can be
//! embedded into other AuraOS surfaces.

pub use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Terminal application state.
pub struct TerminalState {
    pub cwd: PathBuf,
    pub scrollback: Vec<String>,
    pub max_lines: usize,
    pub input: String,
    pub size: (u16, u16),
}

impl TerminalState {
    pub fn new() -> Self {
        Self {
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
            scrollback: Vec::new(),
            max_lines: 1000,
            input: String::new(),
            size: (80, 24),
        }
    }

    pub fn push_line(&mut self, line: String) {
        self.scrollback.push(line);
        if self.scrollback.len() > self.max_lines {
            self.scrollback.remove(0);
        }
    }

    pub fn visible_lines(&self, rows: usize) -> &[String] {
        let start = self.scrollback.len().saturating_sub(rows);
        &self.scrollback[start..]
    }
}

/// Shell command spawn helper.
pub fn spawn_shell_command(
    cmd: &str,
    shell: &str,
    cwd: &PathBuf,
    tx: &Sender<String>,
) {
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

/// Default terminal shell lookup.
pub fn default_shell() -> String {
    std::env::var("AURA_TERMINAL_SHELL")
        .or_else(|_| std::env::var("SHELL"))
        .unwrap_or_else(|_| "aura-sh".into())
}
