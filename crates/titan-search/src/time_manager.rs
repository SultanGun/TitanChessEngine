//! Time management. Stub for M0/M1 — planned for M2.

use std::time::{Duration, Instant};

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
}
