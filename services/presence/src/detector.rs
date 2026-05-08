//! Individual sensor detectors
//!
//! Each detector polls one signal source and returns a SensorReading.
//! The fusion engine combines them into a single PresenceState.

use crate::PresenceSensor;

/// A reading from one sensor
#[derive(Debug, Clone)]
pub struct SensorReading {
    pub sensor: PresenceSensor,
    /// 0.0 = definitely not present, 1.0 = definitely present
    pub presence_score: f32,
    /// How confident we are in this reading
    pub confidence: f32,
    pub timestamp: u64,
}

impl SensorReading {
    pub fn unavailable(sensor: PresenceSensor) -> Self {
        Self {
            sensor,
            presence_score: 0.5,  // uncertain
            confidence: 0.0,      // not reliable
            timestamp: now_secs(),
        }
    }
}

/// Check keyboard/mouse activity via /proc/interrupts or input event files
pub fn read_input_activity() -> (SensorReading, SensorReading) {
    let active = check_input_active();
    let score = if active { 0.95 } else { 0.1 };

    let kbd = SensorReading {
        sensor: PresenceSensor::Keyboard,
        presence_score: score,
        confidence: 0.8,
        timestamp: now_secs(),
    };

    let mouse = SensorReading {
        sensor: PresenceSensor::Mouse,
        presence_score: score,
        confidence: 0.8,
        timestamp: now_secs(),
    };

    (kbd, mouse)
}

/// Check if camera device is present (not if face is detected — that requires CV)
pub fn read_camera_availability() -> SensorReading {
    let available = std::path::Path::new("/dev/video0").exists()
        || std::path::Path::new("/dev/video1").exists();

    SensorReading {
        sensor: PresenceSensor::Camera,
        presence_score: if available { 0.5 } else { 0.5 }, // uncertain until CV runs
        confidence: if available { 0.3 } else { 0.0 },
        timestamp: now_secs(),
    }
}

/// Check microphone — voice activity detection (placeholder: checks if mic exists)
pub fn read_microphone() -> SensorReading {
    let has_mic = std::path::Path::new("/dev/snd").exists();

    SensorReading {
        sensor: PresenceSensor::Microphone,
        presence_score: 0.5,  // needs real VAD to be useful
        confidence: if has_mic { 0.2 } else { 0.0 },
        timestamp: now_secs(),
    }
}

/// Check input activity by looking at /proc/interrupts for keyboard/mouse IRQs
fn check_input_active() -> bool {
    // Look for recent activity via /proc/stat or /sys/class/input
    // For now: check if any input device files exist
    if let Ok(entries) = std::fs::read_dir("/sys/class/input") {
        let count = entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                name.starts_with("event")
            })
            .count();
        return count > 0;
    }
    false
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
