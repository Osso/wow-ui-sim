use std::time::Instant;

/// A call that runs now, with the events recorded in it.
#[derive(Debug, Clone)]
pub struct MeasuredCall {
    start: Instant,
    start_bytes: usize,
    pub events: Vec<(String, Measurement)>,
}

#[derive(Debug, Clone, Copy)]
pub struct Measurement {
    pub seconds: f64,
    pub allocated: usize,
    pub deallocated: usize,
}

impl MeasuredCall {
    pub fn begin(bytes: usize) -> Self {
        Self {
            start: Instant::now(),
            start_bytes: bytes,
            events: Vec::new(),
        }
    }

    pub fn measure(&self, bytes: usize) -> Measurement {
        Measurement {
            seconds: self.start.elapsed().as_secs_f64(),
            allocated: bytes.saturating_sub(self.start_bytes),
            deallocated: self.start_bytes.saturating_sub(bytes),
        }
    }
}
