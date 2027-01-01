use super::state::SimState;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct ManualClock {
    pub elapsed: Duration,
    pub now: Instant,
}

impl SimState {
    /// The sole Lua-visible elapsed-time accessor; profiling stays real.
    pub fn clock_elapsed(&self) -> Duration {
        self.manual_clock
            .map_or_else(|| self.start_time.elapsed(), |clock| clock.elapsed)
    }

    /// WM47 Q2: the cached unsigned millisecond clock that GetTime reads.
    pub fn cached_clock_ms(&self) -> u32 {
        self.clock_elapsed().as_millis() as u32
    }

    /// Scheduling coordinate, independent of the chosen GetTime epoch.
    pub fn clock_now(&self) -> Instant {
        self.manual_clock
            .map_or_else(Instant::now, |clock| clock.now)
    }
}
