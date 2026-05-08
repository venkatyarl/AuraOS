//! AuraOS Companion — Speech Recognition
//!
//! Uses the `whisper-cli` binary (whisper.cpp) for transcription.
//! Supports:
//!   - Wake word detection ("Hey Aura")
//!   - Continuous listening mode
//!   - One-shot transcription of a WAV file
//!
//! Phase 1: shell out to `whisper-cli` or `whisper` binary.
//! Phase 4: Rust-native inference via candle-whisper.

pub mod capture;

use std::process::Command;
use std::path::PathBuf;
use thiserror::Error;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum WhisperError {
    #[error("whisper binary not found — install whisper.cpp")]
    BinaryNotFound,
    #[error("transcription failed: {0}")]
    TranscriptionFailed(String),
    #[error("model not found at {0}")]
    ModelNotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("microphone error: {0}")]
    Microphone(String),
}

// ── Configuration ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct WhisperConfig {
    /// Path to whisper model file (ggml-base.en.bin or similar)
    pub model_path: PathBuf,
    /// Language hint ("en", "auto", etc.)
    pub language: String,
    /// Which binary to use
    pub binary: WhisperBinary,
    /// Silence threshold for end-of-speech detection (ms)
    pub silence_threshold_ms: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WhisperBinary {
    /// whisper.cpp CLI (`whisper-cli` or `main`)
    WhisperCpp,
    /// OpenAI whisper Python CLI (`whisper`)
    OpenAiCli,
    /// Faster-Whisper (`faster-whisper`)
    FasterWhisper,
}

impl Default for WhisperConfig {
    fn default() -> Self {
        Self {
            model_path: PathBuf::from("/opt/auraos/models/ggml-base.en.bin"),
            language: "en".into(),
            binary: WhisperBinary::WhisperCpp,
            silence_threshold_ms: 1500,
        }
    }
}

// ── Transcription result ──────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Transcript {
    /// Recognized text (trimmed)
    pub text: String,
    /// Confidence estimate 0.0–1.0 (heuristic from length and binary)
    pub confidence: f32,
    /// Whether the wake word was detected before this transcript
    pub wake_word_triggered: bool,
}

impl Transcript {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

// ── Wake word ─────────────────────────────────────────────────────────────────

/// Configured wake words (case-insensitive prefix match)
const WAKE_WORDS: &[&str] = &["hey aura", "aura", "ok aura"];

pub struct WakeWordDetector;

impl WakeWordDetector {
    /// Returns true and strips the wake word prefix if detected
    pub fn detect(text: &str) -> (bool, String) {
        let lower = text.trim().to_lowercase();
        for wake in WAKE_WORDS {
            if lower.starts_with(wake) {
                let remainder = text.trim()[wake.len()..]
                    .trim_start_matches(|c: char| c.is_whitespace() || c == ',' || c == '.' || c == '!')
                    .to_string();
                return (true, remainder);
            }
        }
        (false, text.trim().to_string())
    }
}

// ── Listening mode ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListeningMode {
    /// Only transcribe after wake word
    WakeWordGated,
    /// Transcribe everything (agent mode — no human needed)
    Continuous,
    /// Single utterance then stop
    OneShot,
}

// ── WhisperService ────────────────────────────────────────────────────────────

/// Shell-based Whisper transcription service
pub struct WhisperService {
    config: WhisperConfig,
    binary_path: String,
}

impl WhisperService {
    /// Create a new service, detecting the available binary
    pub fn new(config: WhisperConfig) -> Result<Self, WhisperError> {
        let binary_path = detect_binary(&config.binary)?;

        if !config.model_path.exists() {
            return Err(WhisperError::ModelNotFound(
                config.model_path.display().to_string(),
            ));
        }

        log::info!(
            "WhisperService initialized: binary={binary_path}, model={}",
            config.model_path.display()
        );

        Ok(Self { config, binary_path })
    }

    /// Transcribe a WAV file, returning the recognized text
    pub fn transcribe_file(&self, wav_path: &std::path::Path) -> Result<Transcript, WhisperError> {
        let output = match self.config.binary {
            WhisperBinary::WhisperCpp => self.run_whisper_cpp(wav_path)?,
            WhisperBinary::OpenAiCli => self.run_openai_cli(wav_path)?,
            WhisperBinary::FasterWhisper => self.run_faster_whisper(wav_path)?,
        };

        let text = output.trim().to_string();
        let (wake, remainder) = WakeWordDetector::detect(&text);

        // Confidence heuristic: longer text = higher confidence
        let confidence = (text.len() as f32 / 100.0).min(1.0).max(0.3);

        Ok(Transcript {
            text: if wake { remainder } else { text },
            confidence,
            wake_word_triggered: wake,
        })
    }

    fn run_whisper_cpp(&self, wav_path: &std::path::Path) -> Result<String, WhisperError> {
        let out = Command::new(&self.binary_path)
            .args([
                "-m", &self.config.model_path.display().to_string(),
                "-l", &self.config.language,
                "-f", &wav_path.display().to_string(),
                "--no-timestamps",
                "-nt",  // no timestamps in output
            ])
            .output()
            .map_err(|e| WhisperError::TranscriptionFailed(e.to_string()))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(WhisperError::TranscriptionFailed(stderr.to_string()));
        }

        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    fn run_openai_cli(&self, wav_path: &std::path::Path) -> Result<String, WhisperError> {
        let out = Command::new(&self.binary_path)
            .args([
                &wav_path.display().to_string(),
                "--model", "base.en",
                "--language", &self.config.language,
                "--output_format", "txt",
                "--fp16", "False",
            ])
            .output()
            .map_err(|e| WhisperError::TranscriptionFailed(e.to_string()))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(WhisperError::TranscriptionFailed(stderr.to_string()));
        }

        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    fn run_faster_whisper(&self, wav_path: &std::path::Path) -> Result<String, WhisperError> {
        let out = Command::new(&self.binary_path)
            .args([
                &wav_path.display().to_string(),
                "--model", "base.en",
                "--language", &self.config.language,
                "--output_format", "txt",
            ])
            .output()
            .map_err(|e| WhisperError::TranscriptionFailed(e.to_string()))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(WhisperError::TranscriptionFailed(stderr.to_string()));
        }

        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }
}

/// Try to locate the whisper binary
fn detect_binary(preferred: &WhisperBinary) -> Result<String, WhisperError> {
    let candidates: &[&str] = match preferred {
        WhisperBinary::WhisperCpp => &["whisper-cli", "main", "whisper"],
        WhisperBinary::OpenAiCli => &["whisper"],
        WhisperBinary::FasterWhisper => &["faster-whisper"],
    };

    for bin in candidates {
        if Command::new("which")
            .arg(bin)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Ok(bin.to_string());
        }
    }

    // Also check common install paths
    let extra_paths = [
        "/opt/auraos/bin/whisper-cli",
        "/usr/local/bin/whisper-cli",
        "/usr/bin/whisper",
    ];
    for path in extra_paths {
        if std::path::Path::new(path).exists() {
            return Ok(path.to_string());
        }
    }

    Err(WhisperError::BinaryNotFound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_word_detected() {
        let (detected, remainder) = WakeWordDetector::detect("Hey Aura what's the weather");
        assert!(detected);
        assert_eq!(remainder, "what's the weather");
    }

    #[test]
    fn wake_word_not_detected() {
        let (detected, text) = WakeWordDetector::detect("play some music");
        assert!(!detected);
        assert_eq!(text, "play some music");
    }

    #[test]
    fn wake_word_exact() {
        let (detected, remainder) = WakeWordDetector::detect("Aura");
        assert!(detected);
        assert_eq!(remainder, "");
    }
}
