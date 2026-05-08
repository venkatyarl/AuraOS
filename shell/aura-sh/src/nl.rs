//! Natural Language Shell Translator
//!
//! Lightweight, deterministic English → shell command translation.
//! Uses regex-based pattern matching. No ML, no external NLP crates.

use regex::Regex;
use std::path::Path;

/// Result of translating a natural language query.
#[derive(Debug, Clone, PartialEq)]
pub enum TranslationResult {
    /// A definite shell command to execute.
    Command(String),
    /// A suggested command that should be confirmed by the user.
    Clarification(String),
    /// Could not translate; no match found.
    Unknown,
}

/// Context used to disambiguate queries.
#[derive(Debug, Clone)]
pub struct Context {
    pub cwd: std::path::PathBuf,
    /// Last up to 5 commands executed.
    pub recent_commands: Vec<String>,
}

impl Context {
    pub fn new(cwd: std::path::PathBuf) -> Self {
        Self { cwd, recent_commands: Vec::new() }
    }

    /// Push a recent command, keeping only the last 5.
    pub fn push_recent(&mut self, cmd: String) {
        self.recent_commands.push(cmd);
        if self.recent_commands.len() > 5 {
            self.recent_commands.remove(0);
        }
    }

    /// Returns true if the current directory is inside a git repository.
    pub fn in_git_repo(&self) -> bool {
        let mut p = self.cwd.as_path();
        loop {
            if p.join(".git").is_dir() {
                return true;
            }
            match p.parent() {
                Some(parent) => p = parent,
                None => return false,
            }
        }
    }

    /// Returns true if a `Cargo.toml` exists in the current directory.
    pub fn has_cargo_toml(&self) -> bool {
        self.cwd.join("Cargo.toml").is_file()
    }

    /// Returns true if a `package.json` exists in the current directory.
    pub fn has_package_json(&self) -> bool {
        self.cwd.join("package.json").is_file()
    }
}

/// A compiled pattern and its generator function.
type PatternRule = (Regex, Box<dyn Fn(&regex::Captures, &Context) -> Option<String> + Send + Sync>);

/// Translates natural language into shell commands.
pub struct NlTranslator {
    patterns: Vec<PatternRule>,
    ctx: Context,
}

impl NlTranslator {
    pub fn new(cwd: std::path::PathBuf) -> Self {
        let mut patterns: Vec<PatternRule> = Vec::new();

        // show me [all] <ext> files [modified today|this week|recently]
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:all\s+)?(\w+)\s+files(?:\s+modified\s+(today|this\s+week|recently))?\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let ext = caps.get(1)?.as_str();
                let time = caps.get(2).map(|m| m.as_str().to_lowercase());
                let mut cmd = format!(r#"find . -name "*.{}""#, ext);
                match time.as_deref() {
                    Some("today") => cmd.push_str(" -mtime 0"),
                    Some("this week") | Some("recently") => cmd.push_str(" -mtime 7"),
                    _ => {}
                }
                Some(cmd)
            }),
        ));

        // what's using the most disk space
        patterns.push((
            Regex::new(r"(?i)^\s*what(?:'s| is)\s+using\s+(?:the\s+)?most\s+disk\s+space\s*$").unwrap(),
            Box::new(|_caps, _ctx| {
                Some("du -sh * | sort -rh | head -n 10".into())
            }),
        ));

        // kill the process on port <port>
        patterns.push((
            Regex::new(r"(?i)^\s*kill\s+(?:the\s+)?process(?:es)?\s+(?:on\s+)?port\s+(\d+)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let port = caps.get(1)?.as_str();
                Some(format!("lsof -ti:{} | xargs kill", port))
            }),
        ));

        // find files containing <text>
        patterns.push((
            Regex::new(r"(?i)^\s*find\s+files\s+containing\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let text = caps.get(1)?.as_str();
                Some(format!(r#"grep -r "{}" ."#, text))
            }),
        ));

        // show running processes
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?running\s+processes\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("ps aux".into())),
        ));

        // show me the <N> largest files
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?(\d+)\s+largest\s+files\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let n = caps.get(1)?.as_str();
                Some(format!(
                    "find . -type f -exec ls -lh {{}} + | sort -k5 -rh | head -n {}",
                    n
                ))
            }),
        ));

        // clear the screen
        patterns.push((
            Regex::new(r"(?i)^\s*clear\s+(?:the\s+)?screen\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("clear".into())),
        ));

        // go to <path>
        patterns.push((
            Regex::new(r"(?i)^\s*go\s+to\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let path = caps.get(1)?.as_str();
                Some(format!("cd {}", path))
            }),
        ));

        // make directory <name>
        patterns.push((
            Regex::new(r"(?i)^\s*make\s+(?:a\s+)?dir(?:ectory)?\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let name = caps.get(1)?.as_str();
                Some(format!("mkdir {}", name))
            }),
        ));

        // remove <file>
        patterns.push((
            Regex::new(r"(?i)^\s*remove\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let file = caps.get(1)?.as_str();
                Some(format!("rm {}", file))
            }),
        ));

        // copy <src> to <dst>
        patterns.push((
            Regex::new(r"(?i)^\s*copy\s+(.+?)\s+to\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let src = caps.get(1)?.as_str();
                let dst = caps.get(2)?.as_str();
                Some(format!("cp {} {}", src, dst))
            }),
        ));

        // move <src> to <dst>
        patterns.push((
            Regex::new(r"(?i)^\s*move\s+(.+?)\s+to\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let src = caps.get(1)?.as_str();
                let dst = caps.get(2)?.as_str();
                Some(format!("mv {} {}", src, dst))
            }),
        ));

        // show current directory
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?current\s+directory\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("pwd".into())),
        ));

        // list files [in <path>]
        patterns.push((
            Regex::new(r"(?i)^\s*list\s+(?:all\s+)?files(?:\s+in\s+(.+?))?\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                if let Some(path) = caps.get(1) {
                    Some(format!("ls {}", path.as_str()))
                } else {
                    Some("ls".into())
                }
            }),
        ));

        // show file <path>
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?file\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let path = caps.get(1)?.as_str();
                Some(format!("cat {}", path))
            }),
        ));

        // search for <pattern> in <path>
        patterns.push((
            Regex::new(r"(?i)^\s*search\s+for\s+(.+?)\s+in\s+(.+?)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let pat = caps.get(1)?.as_str();
                let path = caps.get(2)?.as_str();
                Some(format!(r#"grep "{}" {}"#, pat, path))
            }),
        ));

        // who am i
        patterns.push((
            Regex::new(r"(?i)^\s*who\s+am\s+i\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("whoami".into())),
        ));

        // what time is it
        patterns.push((
            Regex::new(r"(?i)^\s*what\s+time\s+is\s+it\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("date".into())),
        ));

        // how much free space
        patterns.push((
            Regex::new(r"(?i)^\s*how\s+much\s+(?:free\s+)?space\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("df -h".into())),
        ));

        // show network connections
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?network\s+connections\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("ss -tuln".into())),
        ));

        // show environment
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?environment\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("env".into())),
        ));

        // export <var>=<value>
        patterns.push((
            Regex::new(r"(?i)^\s*export\s+(\w+)\s*=\s*(.+)\s*$").unwrap(),
            Box::new(|caps, _ctx| {
                let var = caps.get(1)?.as_str();
                let val = caps.get(2)?.as_str();
                Some(format!("export {}={}", var, val))
            }),
        ));

        // exit
        patterns.push((
            Regex::new(r"(?i)^\s*exit\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("exit".into())),
        ));

        // help
        patterns.push((
            Regex::new(r"(?i)^\s*help\s*$").unwrap(),
            Box::new(|_caps, _ctx| Some("help".into())),
        ));

        // Context-aware patterns ------------------------------------------------

        // show changes → git diff if in git repo
        patterns.push((
            Regex::new(r"(?i)^\s*show\s+(?:me\s+)?(?:the\s+)?changes\s*$").unwrap(),
            Box::new(|_caps, ctx| {
                if ctx.in_git_repo() {
                    Some("git diff".into())
                } else {
                    None
                }
            }),
        ));

        // build → cargo build if Cargo.toml present
        patterns.push((
            Regex::new(r"(?i)^\s*build\s*$").unwrap(),
            Box::new(|_caps, ctx| {
                if ctx.has_cargo_toml() {
                    Some("cargo build".into())
                } else if ctx.has_package_json() {
                    Some("npm run build".into())
                } else {
                    None
                }
            }),
        ));

        // test → cargo test if Cargo.toml present
        patterns.push((
            Regex::new(r"(?i)^\s*test\s*$").unwrap(),
            Box::new(|_caps, ctx| {
                if ctx.has_cargo_toml() {
                    Some("cargo test".into())
                } else if ctx.has_package_json() {
                    Some("npm test".into())
                } else {
                    None
                }
            }),
        ));

        // run → cargo run if Cargo.toml present
        patterns.push((
            Regex::new(r"(?i)^\s*run\s*$").unwrap(),
            Box::new(|_caps, ctx| {
                if ctx.has_cargo_toml() {
                    Some("cargo run".into())
                } else if ctx.has_package_json() {
                    Some("npm start".into())
                } else {
                    None
                }
            }),
        ));

        Self {
            patterns,
            ctx: Context::new(cwd),
        }
    }

    /// Update the current working directory context.
    pub fn set_cwd(&mut self, cwd: std::path::PathBuf) {
        self.ctx.cwd = cwd;
    }

    /// Record a recently executed command (keeps last 5).
    pub fn push_recent(&mut self, cmd: String) {
        self.ctx.push_recent(cmd);
    }

    /// Translate a natural language query into a shell command.
    pub fn translate(&self, input: &str) -> TranslationResult {
        let normalized = input.trim().to_lowercase();

        for (re, generator) in &self.patterns {
            if let Some(caps) = re.captures(&normalized) {
                if let Some(cmd) = generator(&caps, &self.ctx) {
                    return TranslationResult::Command(cmd);
                }
            }
        }

        // Fuzzy fallback: try matching substrings against known pattern descriptions
        if let Some(suggestion) = self.fuzzy_suggest(&normalized) {
            return TranslationResult::Clarification(suggestion);
        }

        TranslationResult::Unknown
    }

    /// Return a list of known pattern descriptions for help text.
    pub fn known_patterns(&self) -> &[&'static str] {
        &KNOWN_PATTERNS
    }

    fn fuzzy_suggest(&self, input: &str) -> Option<String> {
        // Very simple keyword-based heuristic
        let keywords: Vec<(&[&str], &str)> = vec![
            (&["file", "largest"], "Did you mean: find . -type f -exec ls -lh {} + | sort -k5 -rh | head -n 10"),
            (&["disk", "space"], "Did you mean: du -sh * | sort -rh | head -n 10"),
            (&["port", "kill"], "Did you mean: lsof -ti:<port> | xargs kill"),
            (&["git", "status"], "Did you mean: git status"),
            (&["git", "log"], "Did you mean: git log"),
        ];
        for (needles, suggestion) in keywords {
            if needles.iter().all(|n| input.contains(n)) {
                return Some(suggestion.to_string());
            }
        }
        None
    }
}

impl Default for NlTranslator {
    fn default() -> Self { Self::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into())) }
}

static KNOWN_PATTERNS: &[&str] = &[
    "show me <ext> files [modified today]",
    "what's using the most disk space",
    "kill the process on port <port>",
    "find files containing <text>",
    "show running processes",
    "show me the <N> largest files",
    "clear the screen",
    "go to <path>",
    "make directory <name>",
    "remove <file>",
    "copy <src> to <dst>",
    "move <src> to <dst>",
    "show current directory",
    "list files [in <path>]",
    "show file <path>",
    "search for <pattern> in <path>",
    "who am i",
    "what time is it",
    "how much free space",
    "show network connections",
    "show environment",
    "export <var>=<value>",
    "exit",
    "help",
    "show changes",
    "build",
    "test",
    "run",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_show_files() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("show me rust files"),
            TranslationResult::Command(r#"find . -name "*.rust""#.into())
        );
        assert_eq!(
            t.translate("show all txt files modified today"),
            TranslationResult::Command(r#"find . -name "*.txt" -mtime 0"#.into())
        );
    }

    #[test]
    fn test_disk_space() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("what's using the most disk space"),
            TranslationResult::Command("du -sh * | sort -rh | head -n 10".into())
        );
    }

    #[test]
    fn test_kill_port() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("kill the process on port 8080"),
            TranslationResult::Command("lsof -ti:8080 | xargs kill".into())
        );
    }

    #[test]
    fn test_go_to() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("go to /tmp"),
            TranslationResult::Command("cd /tmp".into())
        );
    }

    #[test]
    fn test_list_files() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("list files"),
            TranslationResult::Command("ls".into())
        );
        assert_eq!(
            t.translate("list files in /tmp"),
            TranslationResult::Command("ls /tmp".into())
        );
    }

    #[test]
    fn test_unknown() {
        let t = NlTranslator::new(std::env::current_dir().unwrap_or_else(|_| Path::new("/").into()));
        assert_eq!(
            t.translate("do the hokey pokey"),
            TranslationResult::Unknown
        );
    }
}
