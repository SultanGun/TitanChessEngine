//! Time management. Stub for M0/M1 — planned for M2.

use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

/// A simple soft deadline holder, used by future iterative deepening.
#[derive(Clone, Copy, Debug)]
pub struct TimeManager {
    pub deadline: Instant,
}

impl TimeManager {
    pub fn for_duration(d: Duration) -> TimeManager {
        TimeManager {
            deadline: Instant::now() + d,
        }
    }

    pub fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }

    pub fn remaining(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }
}
