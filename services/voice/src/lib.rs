//! AuraOS Voice-Native OS — wake word, pipeline, commands, responses
//!
//! Pragmatic v1: energy-based wake detection, keyword command matching,
//! bus-native orchestration of whisper (STT), intents, action-runtime, and TTS.

use serde_json::Value;
use std::path::Path;

// ═══════════════════════════════════════════════════════════════════════════════
// 1. WAKE WORD DETECTOR (energy-based v1)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct WakeWordDetector {
    pub enabled: bool,
    pub sensitivity: u8,
    pub energy_threshold: f32,
    pub min_speech_ms: u32,
    pub max_speech_ms: u32,
    quiet_frames: u32,
    loud_frames: u32,
    speech_frames: u32,
    detector_state: DetectorState,
}

#[derive(Debug, Clone, PartialEq)]
enum DetectorState {
    Idle,
    Quiet,
    Rising,
    Triggered,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WakeEvent {
    None,
    WakeDetected,
    SpeechEnd,
}

impl WakeWordDetector {
    pub fn new() -> Self {
        let sensitivity: u8 = std::env::var("AURA_VOICE_WAKE_SENSITIVITY")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(5)
            .clamp(1, 10);
        // Higher sensitivity = lower threshold (easier to trigger)
        let energy_threshold = 0.055 - (sensitivity as f32 * 0.005);

        Self {
            enabled: true,
            sensitivity,
            energy_threshold,
            min_speech_ms: 1000,
            max_speech_ms: 3000,
            quiet_frames: 0,
            loud_frames: 0,
            speech_frames: 0,
            detector_state: DetectorState::Idle,
        }
    }

    pub fn reset(&mut self) {
        self.quiet_frames = 0;
        self.loud_frames = 0;
        self.speech_frames = 0;
        self.detector_state = DetectorState::Idle;
    }

    /// Process a 10 ms audio frame. Returns WakeEvent.
    pub fn process_frame(&mut self, samples: &[f32]) -> WakeEvent {
        if !self.enabled {
            return WakeEvent::None;
        }
        let energy = frame_rms(samples);
        let loud = energy > self.energy_threshold;

        match self.detector_state {
            DetectorState::Idle => {
                if !loud {
                    self.quiet_frames += 1;
                    if self.quiet_frames >= 20 {
                        self.detector_state = DetectorState::Quiet;
                    }
                } else {
                    self.quiet_frames = 0;
                }
                WakeEvent::None
            }
            DetectorState::Quiet => {
                if loud {
                    self.loud_frames += 1;
                    if self.loud_frames >= 30 {
                        self.detector_state = DetectorState::Rising;
                    }
                } else {
                    self.loud_frames = 0;
                    if self.quiet_frames >= 100 {
                        self.reset();
                    } else {
                        self.quiet_frames += 1;
                    }
                }
                WakeEvent::None
            }
            DetectorState::Rising => {
                if loud {
                    self.speech_frames += 1;
                    let ms = self.speech_frames * 10;
                    if ms >= self.min_speech_ms && ms <= self.max_speech_ms {
                        self.detector_state = DetectorState::Triggered;
                        return WakeEvent::WakeDetected;
                    }
                } else {
                    self.speech_frames = 0;
                }
                WakeEvent::None
            }
            DetectorState::Triggered => {
                if !loud {
                    self.reset();
                    return WakeEvent::SpeechEnd;
                }
                WakeEvent::None
            }
        }
    }
}

fn frame_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    (sum_sq / samples.len() as f32).sqrt()
}

// ═══════════════════════════════════════════════════════════════════════════════
// 2. VOICE STATE & PIPELINE
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, PartialEq)]
pub enum VoiceState {
    Idle,
    Listening { started_at: u64 },
    Processing { transcript: String },
    Responding { response: String },
    Cooldown,
}

impl std::fmt::Display for VoiceState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VoiceState::Idle => write!(f, "idle"),
            VoiceState::Listening { .. } => write!(f, "listening"),
            VoiceState::Processing { .. } => write!(f, "processing"),
            VoiceState::Responding { .. } => write!(f, "responding"),
            VoiceState::Cooldown => write!(f, "cooldown"),
        }
    }
}

pub struct VoicePipeline {
    pub state: VoiceState,
    pub wake_detector: WakeWordDetector,
    pub command_library: CommandLibrary,
    pub response_generator: ResponseGenerator,
    pub pending_response_key: Option<String>,
    audio_buffer: Vec<f32>,
    silence_frames: u32,
    sample_rate: u32,
    cooldown_until: u64,
}

impl VoicePipeline {
    pub fn new() -> Self {
        Self {
            state: VoiceState::Idle,
            wake_detector: WakeWordDetector::new(),
            command_library: CommandLibrary::new(),
            response_generator: ResponseGenerator::new(),
            pending_response_key: None,
            audio_buffer: Vec::new(),
            silence_frames: 0,
            sample_rate: 16000,
            cooldown_until: 0,
        }
    }

    pub fn transition(&mut self, new_state: VoiceState) -> Option<VoiceState> {
        if self.state == new_state {
            return None;
        }
        let old = self.state.clone();
        self.state = new_state.clone();
        if matches!(new_state, VoiceState::Cooldown) {
            self.cooldown_until = now_secs() + 2;
        }
        Some(old)
    }

    pub fn try_leave_cooldown(&mut self) {
        if matches!(self.state, VoiceState::Cooldown) && now_secs() >= self.cooldown_until {
            self.state = VoiceState::Idle;
            self.wake_detector.reset();
        }
    }

    /// Accumulate audio while Listening and detect end-of-speech.
    /// Returns `true` when 1500 ms of silence have been observed.
    pub fn accumulate_audio(&mut self, samples: &[f32]) -> bool {
        self.audio_buffer.extend_from_slice(samples);
        let energy = frame_rms(samples);
        if energy < self.wake_detector.energy_threshold * 0.6 {
            self.silence_frames += 1;
        } else {
            self.silence_frames = 0;
        }
        // 150 frames @ 10 ms = 1500 ms silence
        self.silence_frames >= 150
    }

    pub fn drain_audio(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.audio_buffer)
    }

    pub fn save_audio_to_wav(&mut self) -> std::io::Result<std::path::PathBuf> {
        let tmp = std::env::temp_dir().join(format!("aura_voice_{}.wav", now_secs()));
        let samples = self.drain_audio();
        write_wav(&tmp, &samples, self.sample_rate)?;
        Ok(tmp)
    }

    pub fn reset_audio(&mut self) {
        self.audio_buffer.clear();
        self.silence_frames = 0;
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ═══════════════════════════════════════════════════════════════════════════════
// 3. COMMAND LIBRARY
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct CommandMatch {
    pub topic: String,
    pub payload: Value,
    pub confidence: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CommandLibrary;

impl CommandLibrary {
    pub fn new() -> Self {
        Self
    }

    /// Keyword-based pattern matching. Returns `None` to fall back to `agent.intent`.
    pub fn match_command(&self, text: &str) -> Option<CommandMatch> {
        let lower = text.to_lowercase();

        // ── Focus time / scribe queries ──────────────────────────────────────
        if lower.contains("focus time") || lower.contains("deep work") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "scribe.query",
                    "payload": { "query": "focus time today", "period": "today" }
                }),
                confidence: 0.95,
            });
        }
        if lower.contains("working on yesterday") || lower.contains("did yesterday") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "scribe.query",
                    "payload": { "query": "what was I working on yesterday", "period": "yesterday" }
                }),
                confidence: 0.9,
            });
        }

        // ── App launchers ────────────────────────────────────────────────────
        if lower.contains("open terminal") || lower.contains("launch terminal") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({ "kind": "open_app", "app_id": "terminal" }),
                confidence: 0.95,
            });
        }
        if lower.contains("calendar") || lower.contains("show me my schedule") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({ "kind": "open_app", "app_id": "calendar" }),
                confidence: 0.95,
            });
        }

        // ── Computer use ─────────────────────────────────────────────────────
        if lower.contains("organize") && lower.contains("download") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "computeruse.execute_goal",
                    "payload": { "goal": "Organize Downloads folder", "target_path": "~/Downloads" }
                }),
                confidence: 0.9,
            });
        }

        // ── Notifications / DND ──────────────────────────────────────────────
        if lower.contains("do not disturb") || lower.contains("dnd") {
            let enable = !lower.contains("off") && !lower.contains("disable");
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "notifications.set_mode",
                    "payload": { "mode": if enable { "dnd" } else { "normal" } }
                }),
                confidence: 0.9,
            });
        }
        if lower.contains("remind me") {
            let reminder = extract_after(&lower, "remind me to ")
                .or_else(|| extract_after(&lower, "remind me "))
                .unwrap_or("");
            let time = extract_time(&lower);
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "notifications.schedule",
                    "payload": { "message": reminder, "time": time }
                }),
                confidence: 0.85,
            });
        }

        // ── Display ──────────────────────────────────────────────────────────
        if lower.contains("dim")
            || lower.contains("brightness down")
            || lower.contains("darker")
        {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "display.set_brightness",
                    "payload": { "level": 0.3 }
                }),
                confidence: 0.9,
            });
        }

        // ── Semantic search ──────────────────────────────────────────────────
        if lower.contains("find my")
            || lower.contains("search for my")
            || lower.contains("where are my")
        {
            let item = extract_after(&lower, "find my ")
                .or_else(|| extract_after(&lower, "search for my "))
                .or_else(|| extract_after(&lower, "where are my "))
                .unwrap_or("");
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "bus_message",
                    "topic": "semantic.search",
                    "payload": { "query": item, "scope": "personal" }
                }),
                confidence: 0.85,
            });
        }

        // ── System status ────────────────────────────────────────────────────
        if lower.trim() == "status" || lower.contains("system status") {
            return Some(CommandMatch {
                topic: "action.execute".into(),
                payload: serde_json::json!({
                    "kind": "query_state",
                    "key": "status"
                }),
                confidence: 0.9,
            });
        }

        None
    }
}

fn extract_after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.find(prefix).map(|i| text[i + prefix.len()..].trim())
}

fn extract_time(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if let Some(pos) = lower.find(" at ") {
        let after = lower[pos + 4..].trim();
        if !after.is_empty() {
            return Some(after.to_string());
        }
    }
    None
}

// ═══════════════════════════════════════════════════════════════════════════════
// 4. RESPONSE GENERATOR
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verbosity {
    Brief,
    Normal,
    Verbose,
}

pub struct ResponseGenerator {
    pub verbosity: Verbosity,
}

impl ResponseGenerator {
    pub fn new() -> Self {
        let v = match std::env::var("AURA_VOICE_VERBOSITY").as_deref() {
            Ok("brief") => Verbosity::Brief,
            Ok("verbose") => Verbosity::Verbose,
            _ => Verbosity::Normal,
        };
        Self { verbosity: v }
    }

    pub fn format_result(&self, key: &str, payload: &Value) -> String {
        match key {
            "scribe.query" => {
                let answer = payload
                    .get("answer")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Got it.");
                self.truncate(answer)
            }
            "action.execute" | "action.completed" => {
                let msg = payload
                    .get("message")
                    .and_then(|v| v.as_str())
                    .or_else(|| payload.get("result").and_then(|v| v.as_str()))
                    .unwrap_or("Done.");
                self.truncate(msg)
            }
            "computeruse.execute_goal" => self.truncate("I've organized your files."),
            "notifications.set_mode" => {
                let mode = payload
                    .get("mode")
                    .and_then(|v| v.as_str())
                    .unwrap_or("normal");
                match mode {
                    "dnd" => "Do not disturb is on.".into(),
                    _ => "Notifications enabled.".into(),
                }
            }
            "notifications.schedule" => self.truncate("Reminder set."),
            "display.set_brightness" => self.truncate("Screen brightness adjusted."),
            "semantic.search" => {
                let results = payload
                    .get("results")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len())
                    .unwrap_or(0);
                if results > 0 {
                    format!("Found {} results.", results)
                } else {
                    "No matches found.".into()
                }
            }
            "initctl.status" | "query_state" => self.truncate("All systems operational."),
            "intent.detected" | "agent.intent_matched" => {
                let action = payload
                    .get("action")
                    .and_then(|v| v.as_str())
                    .unwrap_or("action");
                format!("Running {}.", action)
            }
            _ => self.truncate("Done."),
        }
    }

    fn truncate(&self, text: &str) -> String {
        match self.verbosity {
            Verbosity::Brief => {
                let first = text.split('.').next().unwrap_or(text);
                let words: Vec<&str> = first.split_whitespace().collect();
                if words.len() > 12 {
                    words[..12].join(" ") + "."
                } else {
                    first.to_string() + "."
                }
            }
            Verbosity::Normal => {
                let words: Vec<&str> = text.split_whitespace().collect();
                if words.len() > 20 {
                    words[..20].join(" ") + "."
                } else {
                    text.to_string()
                }
            }
            Verbosity::Verbose => text.to_string(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 5. WAV WRITER (for whisper transcription)
// ═══════════════════════════════════════════════════════════════════════════════

pub fn write_wav(path: &Path, samples: &[f32], sample_rate: u32) -> std::io::Result<()> {
    use std::io::Write;
    let data_len = samples.len() * 2;
    let file_len = 36 + data_len;

    let mut file = std::fs::File::create(path)?;
    file.write_all(b"RIFF")?;
    file.write_all(&(file_len as u32).to_le_bytes())?;
    file.write_all(b"WAVE")?;

    file.write_all(b"fmt ")?;
    file.write_all(&(16u32).to_le_bytes())?; // subchunk size
    file.write_all(&(1u16).to_le_bytes())?; // PCM
    file.write_all(&(1u16).to_le_bytes())?; // mono
    file.write_all(&(sample_rate as u32).to_le_bytes())?;
    file.write_all(&(sample_rate as u32 * 2).to_le_bytes())?; // byte rate
    file.write_all(&(2u16).to_le_bytes())?; // block align
    file.write_all(&(16u16).to_le_bytes())?; // bits per sample

    file.write_all(b"data")?;
    file.write_all(&(data_len as u32).to_le_bytes())?;

    for &sample in samples {
        let s = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        file.write_all(&s.to_le_bytes())?;
    }
    Ok(())
}
