//! Session switch coordinator
//! Orchestrates the visual + state transition between two user sessions

use crate::{SwitchAnimation, now_secs};

/// Coordinates a session switch at the compositor level
pub struct SwitchCoordinator {
    pub animation: SwitchAnimation,
    pub target_ms: u64,
}

impl SwitchCoordinator {
    pub fn new(animation: SwitchAnimation) -> Self {
        let target_ms = match animation {
            SwitchAnimation::Instant => 0,
            SwitchAnimation::Dissolve => 200,
            SwitchAnimation::Crossfade => 250,
            SwitchAnimation::Slide => 300,
        };
        Self { animation, target_ms }
    }

    /// Execute the switch sequence
    /// Phase 1: just log the intent — actual compositor animation in Phase 3
    pub fn execute(&self, from_user: Option<&str>, to_user: &str) -> SwitchResult {
        let start = now_secs();

        log::info!(
            "Switch: {:?} from={:?} to={} (target {}ms)",
            self.animation,
            from_user,
            to_user,
            self.target_ms
        );

        // Phase 3: coordinate with compositor for visual transition
        // Phase 1: instant (no real animation runtime yet)
        if self.animation != SwitchAnimation::Instant {
            // Simulate animation delay in Phase 1 — remove in Phase 3
            std::thread::sleep(std::time::Duration::from_millis(
                self.target_ms.min(50), // cap at 50ms in simulation
            ));
        }

        let elapsed_ms = (now_secs() - start) * 1000;

        SwitchResult {
            success: true,
            elapsed_ms,
            met_target: elapsed_ms <= self.target_ms || self.animation == SwitchAnimation::Instant,
        }
    }
}

pub struct SwitchResult {
    pub success: bool,
    pub elapsed_ms: u64,
    pub met_target: bool,
}
