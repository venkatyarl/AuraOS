//! AuraOS: aura-companion-tts
//! Text-to-Speech service with priority queue and multiple voice support.

use std::process::{Command, Stdio};
use std::collections::VecDeque;
use thiserror::Error;
use uuid::Uuid;

/// Error type for TTS operations.
#[derive(Error, Debug)]
pub enum TtsError {
    #[error("Engine not available: {0}")]
    EngineNotAvailable(String),
    
    #[error("Speech failed: {0}")]
    SpeechFailed(String),
    
    #[error("Queue is empty")]
    QueueEmpty,
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Voice preset for speech synthesis.
#[derive(Debug, Clone, PartialEq)]
pub enum Voice {
    /// Default system voice
    Default,
    /// Male voice
    Male,
    /// Female voice
    Female,
    /// Child voice
    Child,
    /// Custom voice specification
    Custom(String),
}

impl Voice {
    /// Convert voice to espeak-ng voice parameter
    fn to_espeak_voice(&self) -> &str {
        match self {
            Voice::Default => "",
            Voice::Male => "male1",
            Voice::Female => "female1",
            Voice::Child => "child1",
            Voice::Custom(v) => v.as_str(),
        }
    }
}

/// Priority level for speech requests.
#[derive(Debug, Clone, PartialEq)]
pub enum SpeechPriority {
    /// Interrupt current speech and cancel queue
    Interrupt,
    /// Add to end of queue
    Queue,
    /// Background priority (lower than normal)
    Background,
}

/// A speech request to be processed by the TTS service.
#[derive(Debug, Clone)]
pub struct SpeechRequest {
    /// Unique identifier for this request
    pub id: String,
    /// Text to synthesize
    pub text: String,
    /// Voice to use for synthesis
    pub voice: Voice,
    /// Priority level
    pub priority: SpeechPriority,
    /// Speech speed (0.5 = half speed, 1.0 = normal, 2.0 = double speed)
    pub speed: f32,
}

impl SpeechRequest {
    /// Create a new speech request with auto-generated UUID
    pub fn new(text: impl Into<String>, voice: Voice, priority: SpeechPriority) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            text: text.into(),
            voice,
            priority,
            speed: 1.0,
        }
    }

    /// Create a new request with custom speed
    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed.clamp(0.5, 2.0);
        self
    }
}

/// Trait for TTS engine implementations.
pub trait TtsEngine: Send {
    /// Synthesize and speak the given request.
    fn speak(&self, req: &SpeechRequest) -> Result<(), TtsError>;
}

/// Espeak-based TTS engine that works on Ubuntu Linux.
pub struct EspeakEngine {
    /// Command to use: "espeak-ng" or "espeak"
    command: String,
}

impl EspeakEngine {
    /// Create a new EspeakEngine, detecting available command.
    pub fn new() -> Result<Self, TtsError> {
        // Check for espeak-ng first (preferred on modern Ubuntu)
        let command = if Command::new("espeak-ng").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok() {
            "espeak-ng".to_string()
        } else if Command::new("espeak").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok() {
            "espeak".to_string()
        } else {
            return Err(TtsError::EngineNotAvailable(
                "Neither espeak-ng nor espeak found in PATH".to_string()
            ));
        };
        
        Ok(Self { command })
    }

    /// Create a new engine or return an error if no engine is available.
    pub fn try_new() -> Option<Self> {
        Self::new().ok()
    }
}

impl TtsEngine for EspeakEngine {
    fn speak(&self, req: &SpeechRequest) -> Result<(), TtsError> {
        let voice_param = req.voice.to_espeak_voice();
        let rate = ((req.speed - 1.0) * 100.0) as i32; // espeak rate is +/- 100
        
        let mut cmd = Command::new(&self.command);
        
        // Add voice parameter if not default
        if !voice_param.is_empty() {
            cmd.arg("-v").arg(voice_param);
        }
        
        // Add rate parameter
        if rate != 0 {
            cmd.arg("-s").arg((150 + rate).to_string()); // base rate 150
        }
        
        // Add punctuation and pause settings
        cmd.arg("-p").arg("0"); // no pause
        
        // Send text via stdin for better control
        cmd.arg("-q").arg("1"); // quiet mode
        
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            stdin.write_all(req.text.as_bytes())?;
        }
        
        child.wait()?;
        
        Ok(())
    }
}

/// TTS Service with priority queue management.
pub struct TtsService {
    #[allow(dead_code)]
    engine: Box<dyn TtsEngine + Send>,
    queue: VecDeque<SpeechRequest>,
    current: Option<SpeechRequest>,
}

impl TtsService {
    /// Create a new TTS service with the given engine.
    pub fn new(engine: Box<dyn TtsEngine + Send>) -> Self {
        Self {
            engine,
            queue: VecDeque::new(),
            current: None,
        }
    }

    /// Create a new service with EspeakEngine if available.
    pub fn with_espeak() -> Result<Self, TtsError> {
        let engine = EspeakEngine::new()?;
        Ok(Self::new(Box::new(engine)))
    }

    /// Enqueue a speech request.
    pub fn enqueue(&mut self, req: SpeechRequest) {
        match req.priority {
            SpeechPriority::Interrupt => {
                self.interrupt_impl(req);
            }
            SpeechPriority::Queue | SpeechPriority::Background => {
                // Insert based on priority (Background goes to back)
                if let SpeechPriority::Background = req.priority {
                    self.queue.push_back(req);
                } else {
                    self.queue.push_front(req);
                }
            }
        }
    }

    /// Interrupt current speech and queue with new request.
    pub fn interrupt(&mut self, req: SpeechRequest) {
        self.interrupt_impl(req);
    }

    /// Internal interrupt implementation.
    fn interrupt_impl(&mut self, req: SpeechRequest) {
        self.queue.clear();
        self.current = Some(req);
        self.process_next();
    }

    /// Process the next item in the queue.
    pub fn process_next(&mut self) {
        if self.current.is_some() {
            return; // Already processing
        }

        if let Some(req) = self.queue.pop_front() {
            self.current = Some(req);
            // In a real implementation, this would be async
            // For now, we just mark it as current
        }
    }

    /// Stop current speech and clear queue.
    pub fn stop(&mut self) {
        self.current = None;
        self.queue.clear();
    }

    /// Get the current speech request, if any.
    pub fn current(&self) -> Option<&SpeechRequest> {
        self.current.as_ref()
    }

    /// Get the queue length.
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    /// Check if service is currently speaking.
    pub fn is_speaking(&self) -> bool {
        self.current.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enqueue_priority() {
        let engine: Box<dyn TtsEngine + Send> = EspeakEngine::try_new()
            .map(|e| Box::new(e) as Box<dyn TtsEngine + Send>)
            .unwrap_or_else(|| {
                // Mock engine for testing when espeak is not available
                struct MockEngine;
                impl TtsEngine for MockEngine {
                    fn speak(&self, _req: &SpeechRequest) -> Result<(), TtsError> {
                        Ok(())
                    }
                }
                Box::new(MockEngine)
            });
        
        let mut service = TtsService::new(engine);
        
        // Test normal queue
        let req1 = SpeechRequest::new("Hello", Voice::Default, SpeechPriority::Queue);
        let req2 = SpeechRequest::new("World", Voice::Female, SpeechPriority::Queue);
        
        service.enqueue(req1);
        service.enqueue(req2);
        
        assert_eq!(service.queue_len(), 2);
        assert!(!service.is_speaking());
        
        // Process next
        service.process_next();
        assert!(service.is_speaking());
        assert_eq!(service.queue_len(), 1);
    }

    #[test]
    fn test_interrupt_clears_queue() {
        let engine: Box<dyn TtsEngine + Send> = EspeakEngine::try_new()
            .map(|e| Box::new(e) as Box<dyn TtsEngine + Send>)
            .unwrap_or_else(|| {
                struct MockEngine;
                impl TtsEngine for MockEngine {
                    fn speak(&self, _req: &SpeechRequest) -> Result<(), TtsError> {
                        Ok(())
                    }
                }
                Box::new(MockEngine)
            });
        
        let mut service = TtsService::new(engine);
        
        // Add multiple items to queue
        for i in 0..5 {
            let req = SpeechRequest::new(format!("Item {}", i), Voice::Default, SpeechPriority::Queue);
            service.enqueue(req);
        }
        
        assert_eq!(service.queue_len(), 5);
        
        // Interrupt with new request
        let interrupt_req = SpeechRequest::new("INTERRUPT!", Voice::Male, SpeechPriority::Interrupt);
        service.interrupt(interrupt_req);
        
        // Queue should be cleared
        assert_eq!(service.queue_len(), 0);
        assert!(service.is_speaking());
    }
}
