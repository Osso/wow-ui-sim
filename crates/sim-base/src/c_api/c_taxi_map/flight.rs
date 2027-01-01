//! The end of a flight. See `docs/specs/classic-flight-master.md`.
use std::time::{Duration, Instant};

use crate::c_api::c_map::WorldPlace;

/// INFERRED: the flight times that players measured (InFlight addon, over 1,300 direct
/// flights) are the length of the path over 29.9 to 30.0, the median on both networks. The
/// client has no speed (answer 654).
const YARDS_PER_SECOND: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// From the start of the flight.
    pub yards: u64,
    pub place: WorldPlace,
}

/// The nodes on the way, the destination last.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub stops: Vec<Stop>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    pub departure: Instant,
    pub stops: Vec<Stop>,
}

impl Landing {
    /// INFERRED: the flight ends at the next node. The client only asks the server
    /// (answer 654).
    pub fn shorten(&mut self, now: Instant) {
        let next = self.stops.iter().position(|stop| now < self.time_of(stop));
        if let Some(next) = next {
            self.stops.truncate(next + 1);
        }
    }

    fn time_of(&self, stop: &Stop) -> Instant {
        self.departure + Duration::from_secs_f64(stop.yards as f64 / YARDS_PER_SECOND)
    }

    /// The place of the landing, when its time has come.
    pub fn place_at(&self, now: Instant) -> Option<WorldPlace> {
        let last = self.stops.last()?;
        (self.time_of(last) <= now).then_some(last.place)
    }
}
