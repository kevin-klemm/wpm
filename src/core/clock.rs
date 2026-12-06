//! Time sources, injectable so timing can be tested.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// A monotonic clock in milliseconds.
pub trait Clock {
    fn now_ms(&self) -> f64;
}

/// The operating system's monotonic clock, counted from when it was created.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> f64 {
        self.origin.elapsed().as_secs_f64() * 1000.0
    }
}

/// A clock that moves only when told to. Clones share the same time, so a
/// test can keep one handle and give another to the code under test.
#[derive(Debug, Clone, Default)]
pub struct ManualClock {
    now: Rc<Cell<f64>>,
}

impl ManualClock {
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the clock forward by `ms`.
    pub fn advance(&self, ms: f64) {
        self.now.set(self.now.get() + ms);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> f64 {
        self.now.get()
    }
}

/// Calendar time, for stamping results with when they were set.
pub trait WallClock {
    /// Milliseconds since the Unix epoch.
    fn epoch_ms(&self) -> f64;
}

/// The operating system's calendar clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemWallClock;

impl WallClock for SystemWallClock {
    fn epoch_ms(&self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or_default()
    }
}

/// A wall clock stopped at one moment, in epoch milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedWallClock(pub f64);

impl WallClock for FixedWallClock {
    fn epoch_ms(&self) -> f64 {
        self.0
    }
}

/// A manual clock doubles as a wall clock, reading its time as epoch
/// milliseconds.
impl WallClock for ManualClock {
    fn epoch_ms(&self) -> f64 {
        self.now.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_clock_advances_shared_time() {
        let clock = ManualClock::new();
        let handle = clock.clone();
        assert_eq!(clock.now_ms(), 0.0);
        handle.advance(1500.0);
        assert_eq!(clock.now_ms(), 1500.0);
    }

    #[test]
    fn system_clock_is_monotonic() {
        let clock = SystemClock::new();
        let a = clock.now_ms();
        let b = clock.now_ms();
        assert!(a >= 0.0 && b >= a);
        assert!(SystemClock::default().now_ms() >= 0.0);
    }

    #[test]
    fn system_wall_clock_reads_the_calendar() {
        // 2020-01-01T00:00:00Z: any real clock is past it.
        assert!(SystemWallClock.epoch_ms() > 1_577_836_800_000.0);
    }

    #[test]
    fn manual_clock_reads_as_wall_time() {
        let clock = ManualClock::new();
        clock.advance(42.0);
        assert_eq!(clock.epoch_ms(), 42.0);
        assert_eq!(FixedWallClock(7.0).epoch_ms(), 7.0);
    }
}
