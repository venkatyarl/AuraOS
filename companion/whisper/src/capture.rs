//! Audio capture with Voice Activity Detection (VAD)
//!
//! Uses cpal for cross-platform microphone input. Implements a simple
//! energy-threshold VAD to detect start/end of speech utterances.
//!
//! Phase 1: File-based testing (drop WAV in /tmp/aura-voice/)
//! Phase 4: Continuous microphone streaming with real VAD

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::path::Path;
use thiserror::Error;

// ── Errors ────────────────────────────────────────────────────────────────────

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error("no audio input device available")]
    NoDevice,
    #[error("failed to build input stream: {0}")]
    StreamBuild(String),
    #[error("failed to write WAV: {0}")]
    WavWrite(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

// ── VAD Configuration ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
pub struct VadConfig {
    /// RMS energy threshold (0.0–1.0). Higher = less sensitive.
    pub energy_threshold: f32,
    /// Silence duration in ms before considering utterance complete
    pub silence_duration_ms: u32,
    /// Minimum speech duration in ms to be considered a valid utterance
    pub min_speech_duration_ms: u32,
    /// Audio to keep before speech start (ms) — captures wake word beginning
    pub pre_roll_ms: u32,
    /// Sample rate expected by downstream (whisper.cpp likes 16kHz)
    pub target_sample_rate: u32,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            energy_threshold: 0.015,
            silence_duration_ms: 1200,
            min_speech_duration_ms: 400,
            pre_roll_ms: 300,
            target_sample_rate: 16000,
        }
    }
}

// ── Audio Capture ─────────────────────────────────────────────────────────────

pub struct AudioCapture {
    config: VadConfig,
    recording: Arc<AtomicBool>,
    /// Ring buffer of recent audio (for pre-roll)
    ring: Arc<Mutex<Vec<f32>>>,
    /// Active recording buffer
    buffer: Arc<Mutex<Vec<f32>>>,
    stream: Option<cpal::Stream>,
    sample_rate: u32,
}

impl AudioCapture {
    /// Create a new capture instance, probing the default input device.
    pub fn new(config: VadConfig) -> Result<Self, CaptureError> {
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or(CaptureError::NoDevice)?;

        let supported = device.default_input_config()
            .map_err(|e| CaptureError::StreamBuild(e.to_string()))?;

        log::info!("Audio device: {:?}, config: {:?}", device.name(), supported);

        let sample_rate = supported.sample_rate().0;

        Ok(Self {
            config,
            recording: Arc::new(AtomicBool::new(false)),
            ring: Arc::new(Mutex::new(Vec::with_capacity(
                (sample_rate as usize * config.pre_roll_ms as usize) / 1000
            ))),
            buffer: Arc::new(Mutex::new(Vec::new())),
            stream: None,
            sample_rate,
        })
    }

    /// Start the audio input stream. Audio is continuously captured to the
    /// ring buffer. When speech is detected, recording begins automatically.
    pub fn start(&mut self) -> Result<(), CaptureError> {
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or(CaptureError::NoDevice)?;
        let config = device.default_input_config()
            .map_err(|e| CaptureError::StreamBuild(e.to_string()))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let threshold = self.config.energy_threshold;
        let silence_samples = (sample_rate as usize * self.config.silence_duration_ms as usize) / 1000;
        let min_speech_samples = (sample_rate as usize * self.config.min_speech_duration_ms as usize) / 1000;
        let pre_roll_samples = (sample_rate as usize * self.config.pre_roll_ms as usize) / 1000;

        let recording = self.recording.clone();
        let ring = self.ring.clone();
        let buffer = self.buffer.clone();

        // VAD state
        let mut silence_count: usize = 0;
        let mut speech_count: usize = 0;
        let mut _has_speech = false;

        let stream = device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                // Convert interleaved stereo → mono if needed
                let mono: Vec<f32> = if channels == 1 {
                    data.to_vec()
                } else {
                    data.chunks(channels)
                        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
                        .collect()
                };

                // Compute RMS energy
                let energy = if mono.is_empty() {
                    0.0
                } else {
                    let sum_sq: f32 = mono.iter().map(|s| s * s).sum();
                    (sum_sq / mono.len() as f32).sqrt()
                };

                let is_speech = energy > threshold;
                let rec = recording.load(Ordering::Relaxed);

                if rec {
                    // Currently recording — accumulate samples
                    buffer.lock().unwrap().extend_from_slice(&mono);

                    if is_speech {
                        silence_count = 0;
                        speech_count += mono.len();
                    } else {
                        silence_count += mono.len();
                        if silence_count > silence_samples && speech_count > min_speech_samples {
                            // End of utterance
                            recording.store(false, Ordering::Relaxed);
                        }
                    }
                } else {
                    // Not recording — update ring buffer and watch for speech
                    {
                        let mut r = ring.lock().unwrap();
                        r.extend_from_slice(&mono);
                        if r.len() > pre_roll_samples {
                            let excess = r.len() - pre_roll_samples;
                            r.drain(0..excess);
                        }
                    }

                    if is_speech {
                        // Start recording — copy pre-roll then continue
                        silence_count = 0;
                        speech_count = mono.len();
                        _has_speech = true;

                        let mut b = buffer.lock().unwrap();
                        b.clear();
                        {
                            let r = ring.lock().unwrap();
                            b.extend_from_slice(&r);
                        }
                        b.extend_from_slice(&mono);

                        recording.store(true, Ordering::Relaxed);
                    }
                }
            },
            move |err| {
                log::error!("Audio stream error: {err}");
            },
            None,
        ).map_err(|e| CaptureError::StreamBuild(e.to_string()))?;

        stream.play().map_err(|e| CaptureError::StreamBuild(e.to_string()))?;
        self.stream = Some(stream);
        log::info!("Audio capture started (sample_rate={sample_rate}, threshold={threshold})");

        Ok(())
    }

    /// Stop the audio stream.
    pub fn stop(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.pause();
        }
        self.recording.store(false, Ordering::Relaxed);
        log::info!("Audio capture stopped");
    }

    /// Check if an utterance has been captured (recording ended).
    pub fn has_utterance(&self) -> bool {
        !self.recording.load(Ordering::Relaxed) && !self.buffer.lock().unwrap().is_empty()
    }

    /// Take the captured utterance samples (f32, mono, device sample rate).
    pub fn take_utterance(&self) -> Option<Vec<f32>> {
        if self.recording.load(Ordering::Relaxed) {
            return None;
        }
        let mut b = self.buffer.lock().unwrap();
        if b.is_empty() {
            None
        } else {
            let samples = b.clone();
            b.clear();
            Some(samples)
        }
    }

    /// Save f32 samples to a 16-bit mono WAV file at the target sample rate.
    /// For now assumes device sample rate matches target; resampling is Phase 4+.
    pub fn save_wav(&self, samples: &[f32], path: &Path) -> Result<(), CaptureError> {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: self.sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut writer = hound::WavWriter::create(path, spec)
            .map_err(|e| CaptureError::WavWrite(e.to_string()))?;

        for &sample in samples {
            let clamped = sample.clamp(-1.0, 1.0);
            let int16 = (clamped * i16::MAX as f32) as i16;
            writer.write_sample(int16)
                .map_err(|e| CaptureError::WavWrite(e.to_string()))?;
        }

        writer.finalize()
            .map_err(|e| CaptureError::WavWrite(e.to_string()))?;

        log::info!("WAV saved: {} ({} samples, {} Hz)", path.display(), samples.len(), self.sample_rate);
        Ok(())
    }

    /// Convenience: capture one utterance and save directly to WAV.
    /// Blocks until speech is detected and silence follows.
    pub fn record_to_wav(&self, path: &Path) -> Result<usize, CaptureError> {
        log::info!("Waiting for speech...");
        loop {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if let Some(samples) = self.take_utterance() {
                let count = samples.len();
                self.save_wav(&samples, path)?;
                return Ok(count);
            }
        }
    }
}

impl Drop for AudioCapture {
    fn drop(&mut self) {
        self.stop();
    }
}
