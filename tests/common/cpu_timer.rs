//! Time limits of performance tests, without the time in which other programs have the core.

use std::time::{Duration, Instant};

use sim_gui::iced_app::cpu_time::thread_cpu_time;

/// Measures the CPU time of the calling thread. Work in other threads and waits for the disk do
/// not count, so a limit that must include them needs an `Instant`.
pub struct CpuTimer {
    cpu: Option<Duration>,
    clock: Instant,
}

impl CpuTimer {
    pub fn start() -> Self {
        Self {
            cpu: thread_cpu_time(),
            clock: Instant::now(),
        }
    }

    /// The clock decides only on Windows, which reports no CPU time here.
    pub fn elapsed(&self) -> Duration {
        match (self.cpu, thread_cpu_time()) {
            (Some(start), Some(now)) => now.saturating_sub(start),
            _ => self.clock.elapsed(),
        }
    }
}

/// The shortest of five runs, so that other load on the machine does not decide.
pub fn shortest_of_five(name: &str, measure: impl FnMut() -> Duration) -> Duration {
    let runs: Vec<Duration> = std::iter::repeat_with(measure).take(5).collect();
    eprintln!("{name} runs: {runs:.2?}");
    runs.into_iter().min().expect("five runs")
}
