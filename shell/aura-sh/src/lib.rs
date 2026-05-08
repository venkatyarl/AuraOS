pub mod builtins;
pub mod coreutils;
pub mod executor;
pub mod nl;
pub mod parser;

use std::collections::HashMap;
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("parse error: {0}")]
    ParseError(String),
    #[error("command not found: {0}")]
    CommandNotFound(String),
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("exit")]
    Exit(i32),
}

pub struct Shell {
    pub env: HashMap<String, String>,
    pub cwd: PathBuf,
    pub exit_code: i32,
    pub previous_cwd: PathBuf,
}

impl Shell {
    pub fn new() -> Self {
        let mut env: HashMap<String, String> = std::env::vars().collect();
        if let Some(home) = dirs::home_dir() {
            env.insert("HOME".into(), home.to_string_lossy().into_owned());
        }
        if let Ok(cwd) = std::env::current_dir() {
            env.insert("PWD".into(), cwd.to_string_lossy().into_owned());
        } else if let Some(home) = dirs::home_dir() {
            env.insert("PWD".into(), home.to_string_lossy().into_owned());
        }
        if !env.contains_key("PATH") {
            env.insert("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into());
        }
        env.insert("SHELL".into(), "aura-sh".into());
        env.insert("AURA_SH_VERSION".into(), VERSION.into());
        let cwd = PathBuf::from(env.get("PWD").cloned().unwrap_or_else(|| "/".into()));
        let previous_cwd = cwd.clone();
        Self { env, cwd, exit_code: 0, previous_cwd }
    }

    pub fn run_line(&mut self, line: &str) -> Result<i32, ShellError> {
        let trimmed = line.trim();
        if trimmed.is_empty() { return Ok(0); }
        let program = parser::parse(trimmed).map_err(ShellError::ParseError)?;
        let mut last_code = 0i32;
        for pipeline in &program.pipelines {
            last_code = executor::execute_pipeline(self, pipeline)?;
        }
        self.exit_code = last_code;
        Ok(last_code)
    }
}

impl Default for Shell {
    fn default() -> Self { Self::new() }
}
