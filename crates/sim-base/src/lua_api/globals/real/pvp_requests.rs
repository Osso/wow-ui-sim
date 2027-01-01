const BURST_LIMIT: u32 = 5;
const BURST_SECONDS: f64 = 2.0;

/// Counts the calls of one request, also the refused ones.
#[derive(Debug, Clone, Copy)]
pub struct Burst {
    calls: u32,
    started: f64,
}

/// The first call starts a new burst.
impl Default for Burst {
    fn default() -> Self {
        Self {
            calls: BURST_LIMIT,
            started: f64::NEG_INFINITY,
        }
    }
}

impl Burst {
    pub fn allows(&mut self, now: f64) -> bool {
        if self.calls >= BURST_LIMIT && now - self.started >= BURST_SECONDS {
            *self = Self {
                calls: 0,
                started: now,
            };
        }
        self.calls += 1;
        self.calls <= BURST_LIMIT
    }
}

#[derive(Debug, Default)]
pub struct PvpRequestBursts {
    pub rated_info: Burst,
    pub rewards: Burst,
    pub options: Burst,
    pub random_battleground: Burst,
}
