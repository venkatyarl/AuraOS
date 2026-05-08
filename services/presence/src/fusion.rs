//! Sensor fusion — combines multiple sensor readings into one PresenceState
//!
//! Uses a weighted average with recency decay.
//! More sensors = higher confidence.

use crate::{PresenceState, UserPresence, PrivacyLevel, PresenceSensor};
use crate::detector::SensorReading;

pub struct PresenceFuser {
    /// Recent readings per sensor
    history: Vec<SensorReading>,
    /// How long (seconds) before a reading expires
    max_age_secs: u64,
    /// How long without activity before user is considered "briefly away"
    idle_threshold_secs: u64,
    /// How long before user is considered fully "away"
    _away_threshold_secs: u64,
}

impl PresenceFuser {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            max_age_secs: 30,
            idle_threshold_secs: 120,   // 2 min idle
            _away_threshold_secs: 300,   // 5 min away
        }
    }

    /// Add new sensor readings
    pub fn ingest(&mut self, readings: Vec<SensorReading>) {
        let now = now_secs();
        // Drop stale readings
        self.history.retain(|r| now.saturating_sub(r.timestamp) < self.max_age_secs);
        // Add new readings (replace same sensor)
        for reading in readings {
            self.history.retain(|r| r.sensor != reading.sensor);
            self.history.push(reading);
        }
    }

    /// Compute current presence state from fused readings
    pub fn fuse(&self) -> PresenceState {
        if self.history.is_empty() {
            return PresenceState::unknown();
        }

        let now = now_secs();

        // Weighted presence score across all sensors
        let (total_weight, weighted_score): (f32, f32) = self.history.iter()
            .map(|r| {
                let age = now.saturating_sub(r.timestamp) as f32;
                let recency = 1.0 - (age / self.max_age_secs as f32).min(1.0);
                let weight = r.confidence * recency;
                (weight, weight * r.presence_score)
            })
            .fold((0.0, 0.0), |(tw, ws), (w, s)| (tw + w, ws + s));

        let overall_confidence = total_weight;
        let presence_score = if total_weight > 0.0 {
            weighted_score / total_weight
        } else {
            0.5
        };

        // Time since last definitive activity
        let last_active = self.history.iter()
            .filter(|r| r.presence_score > 0.7)
            .map(|r| r.timestamp)
            .max()
            .unwrap_or(0);
        let secs_since_active = now.saturating_sub(last_active);

        // Map to UserPresence
        let user = if overall_confidence < 0.2 {
            UserPresence::Unknown
        } else if presence_score > 0.7 {
            if secs_since_active < 30 {
                UserPresence::Active
            } else {
                UserPresence::Idle
            }
        } else if presence_score > 0.3 {
            if secs_since_active < self.idle_threshold_secs {
                UserPresence::BrieflyAway
            } else {
                UserPresence::Away
            }
        } else {
            UserPresence::Away
        };

        let sensors_contributing: Vec<PresenceSensor> = self.history.iter()
            .filter(|r| r.confidence > 0.3)
            .map(|r| r.sensor)
            .collect();

        PresenceState {
            user,
            privacy: PrivacyLevel::Private, // camera CV not yet implemented
            since: now,
            confidence: overall_confidence.min(1.0),
            sensors_contributing,
        }
    }
}

impl Default for PresenceFuser {
    fn default() -> Self { Self::new() }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
