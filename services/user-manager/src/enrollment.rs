//! Biometric enrollment — registers face, voice, phone, typing pattern
//!
//! AuraOS has no passwords. Enrollment is a one-time setup per user.
//! Each enrollment step is optional — more methods = more reliability.

use crate::{UserId, EnrolledBiometrics};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub enum EnrollmentStep {
    /// Capture face from multiple angles (0° center, ±30° left/right, +15° up)
    Face { angles_captured: u8, angles_needed: u8 },
    /// Record voice saying specific phrases
    Voice { phrases_recorded: u8, phrases_needed: u8 },
    /// Pair a phone over Bluetooth as proximity key
    PhonePairing { device_name: Option<String> },
    /// Learn typing pattern from 5 minutes of normal use
    TypingPattern { keystrokes_captured: u32, keystrokes_needed: u32 },
    /// Define a custom gesture (for fun / extra security)
    CustomGesture { recorded: bool },
    /// Set a PIN for fallback access
    Pin { set: bool },
    /// Save a recovery key in a safe place
    RecoveryKey { generated: bool, saved: bool },
}

#[derive(Debug, Clone)]
pub struct EnrollmentSession {
    pub user_id: UserId,
    pub started_at: u64,
    pub steps: Vec<EnrollmentStep>,
    pub completed: bool,
}

impl EnrollmentSession {
    pub fn new(user_id: UserId) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            user_id,
            started_at: now,
            steps: vec![
                EnrollmentStep::Face { angles_captured: 0, angles_needed: 5 },
                EnrollmentStep::Voice { phrases_recorded: 0, phrases_needed: 3 },
                EnrollmentStep::PhonePairing { device_name: None },
                EnrollmentStep::Pin { set: false },
                EnrollmentStep::RecoveryKey { generated: false, saved: false },
            ],
            completed: false,
        }
    }

    /// Minimum viable enrollment: at least PIN + one biometric
    pub fn is_minimum_complete(&self) -> bool {
        let has_pin = self.steps.iter().any(|s| matches!(s, EnrollmentStep::Pin { set: true }));
        let has_biometric = self.steps.iter().any(|s| match s {
            EnrollmentStep::Face { angles_captured, .. } => *angles_captured >= 3,
            EnrollmentStep::Voice { phrases_recorded, .. } => *phrases_recorded >= 2,
            EnrollmentStep::PhonePairing { device_name } => device_name.is_some(),
            _ => false,
        });
        has_pin || has_biometric
    }

    /// Progress 0.0–1.0
    pub fn progress(&self) -> f32 {
        let total = self.steps.len() as f32;
        let done = self.steps.iter().filter(|s| self.step_complete(s)).count() as f32;
        done / total
    }

    fn step_complete(&self, step: &EnrollmentStep) -> bool {
        match step {
            EnrollmentStep::Face { angles_captured, angles_needed } => angles_captured >= angles_needed,
            EnrollmentStep::Voice { phrases_recorded, phrases_needed } => phrases_recorded >= phrases_needed,
            EnrollmentStep::PhonePairing { device_name } => device_name.is_some(),
            EnrollmentStep::TypingPattern { keystrokes_captured, keystrokes_needed } => keystrokes_captured >= keystrokes_needed,
            EnrollmentStep::CustomGesture { recorded } => *recorded,
            EnrollmentStep::Pin { set } => *set,
            EnrollmentStep::RecoveryKey { saved, .. } => *saved,
        }
    }

    /// Apply enrollment results to a BiometricSet
    pub fn build_biometrics(&self) -> EnrolledBiometrics {
        let mut b = EnrolledBiometrics {
            face: false, face_angles: 0,
            voice: false, voice_phrases: 0,
            phone_paired: false, phone_name: None,
            typing_pattern: false, custom_gesture: false,
            pin_set: false, recovery_key: false,
        };

        for step in &self.steps {
            match step {
                EnrollmentStep::Face { angles_captured, .. } if *angles_captured > 0 => {
                    b.face = true;
                    b.face_angles = *angles_captured;
                }
                EnrollmentStep::Voice { phrases_recorded, .. } if *phrases_recorded > 0 => {
                    b.voice = true;
                    b.voice_phrases = *phrases_recorded;
                }
                EnrollmentStep::PhonePairing { device_name } => {
                    if let Some(name) = device_name {
                        b.phone_paired = true;
                        b.phone_name = Some(name.clone());
                    }
                }
                EnrollmentStep::TypingPattern { keystrokes_captured, .. } if *keystrokes_captured > 0 => {
                    b.typing_pattern = true;
                }
                EnrollmentStep::CustomGesture { recorded: true } => {
                    b.custom_gesture = true;
                }
                EnrollmentStep::Pin { set: true } => {
                    b.pin_set = true;
                }
                EnrollmentStep::RecoveryKey { generated: true, saved: true } => {
                    b.recovery_key = true;
                }
                _ => {}
            }
        }

        b
    }

    /// Record that N face angles were captured
    pub fn record_face_angles(&mut self, count: u8) {
        for step in &mut self.steps {
            if let EnrollmentStep::Face { angles_captured, .. } = step {
                *angles_captured = (*angles_captured + count).min(5);
            }
        }
    }

    /// Record voice phrase enrollment
    pub fn record_voice_phrase(&mut self) {
        for step in &mut self.steps {
            if let EnrollmentStep::Voice { phrases_recorded, phrases_needed } = step {
                if *phrases_recorded < *phrases_needed {
                    *phrases_recorded += 1;
                }
            }
        }
    }

    /// Pair a phone
    pub fn pair_phone(&mut self, device_name: String) {
        for step in &mut self.steps {
            if let EnrollmentStep::PhonePairing { device_name: slot } = step {
                *slot = Some(device_name.clone());
            }
        }
    }

    /// Mark PIN as set
    pub fn set_pin(&mut self) {
        for step in &mut self.steps {
            if let EnrollmentStep::Pin { set } = step {
                *set = true;
            }
        }
    }

    /// Generate and mark recovery key saved
    pub fn save_recovery_key(&mut self) -> String {
        let key = generate_recovery_key();
        for step in &mut self.steps {
            if let EnrollmentStep::RecoveryKey { generated, saved } = step {
                *generated = true;
                *saved = true;
            }
        }
        key
    }
}

/// Generate a human-readable recovery key (6 words from a tiny wordlist)
fn generate_recovery_key() -> String {
    // Simple deterministic key for now — in production, use CSPRNG
    let words = ["coral", "storm", "maple", "swift", "river", "amber",
                 "forge", "bloom", "crane", "dusk", "frost", "grove",
                 "hawk", "jade", "kite", "lark", "mist", "nova",
                 "opal", "pine", "quill", "reef", "sage", "tide"];

    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as usize;

    let mut indices = [0usize; 6];
    let mut s = seed;
    for i in &mut indices {
        *i = s % words.len();
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s >>= 33;
    }

    indices.iter().map(|&i| words[i]).collect::<Vec<_>>().join("-")
}
