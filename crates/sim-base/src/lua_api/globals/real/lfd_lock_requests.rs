use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct LfdLockRequestState {
    pub player_throttle: Throttle,
    pub party_throttle: Throttle,
    pub connection_present: bool,
    pub reply_pending: bool,
    /// The sent requests: true for the player, false for the party.
    pub submitted_player_flags: Vec<bool>,
}

impl LfdLockRequestState {
    /// Without a connection the client sends nothing.
    pub fn send(&mut self, player: bool) {
        if self.connection_present {
            self.submitted_player_flags.push(player);
            self.reply_pending = true;
        }
    }

    /// The request of the client at each world entry. It does not count for the throttle.
    pub fn enter_world(&mut self) {
        self.send(true);
    }
}

/// One call in a second and two in ten seconds. The unit is INFERRED.
#[derive(Debug, Default)]
pub struct Throttle {
    short: FixedWindow,
    long: FixedWindow,
}

impl Throttle {
    /// A call that only the long window refuses still uses up the short one.
    pub fn admits(&mut self, now: Instant) -> bool {
        self.short.admits(now, Duration::from_secs(1), 1)
            && self.long.admits(now, Duration::from_secs(10), 2)
    }
}

/// INFERRED: a window starts with the first call after the end of the last one.
#[derive(Debug, Default)]
struct FixedWindow {
    start: Option<Instant>,
    calls: u32,
}

impl FixedWindow {
    fn admits(&mut self, now: Instant, length: Duration, limit: u32) -> bool {
        let running = self
            .start
            .filter(|&start| now.saturating_duration_since(start) < length);
        if running.is_none() {
            *self = Self {
                start: Some(now),
                calls: 0,
            };
        }
        let admitted = self.calls < limit;
        self.calls += u32::from(admitted);
        admitted
    }
}
