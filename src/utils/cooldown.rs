//! Cooldown utility

use std::time::Duration;

/// Cooldown manager
pub struct Cooldown {
    duration: Duration,
}

impl Cooldown {
    /// Create a new cooldown with given duration in seconds
    pub fn new(seconds: u64) -> Self {
        Self {
            duration: Duration::from_secs(seconds),
        }
    }

    /// Get the cooldown duration
    pub fn duration(&self) -> Duration {
        self.duration
    }
}
