//! The end of a flight. See `docs/specs/classic-flight-master.md`.
use std::time::{Duration, Instant};

use rilua::LuaResult;
use rilua::vm::state::LuaState;

use crate::c_api::c_map::{WorldPlace, move_player};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;

/// INFERRED: the flight times that players measured (InFlight addon, over 1,300 direct
/// flights) are the length of the path over 29.9 to 30.0, the median on both networks. The
/// client has no speed (answer 654).
const YARDS_PER_SECOND: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stop {
    /// From the start of the flight.
    pub(super) yards: u64,
    pub(super) place: WorldPlace,
}

/// The nodes on the way, the destination last.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub(super) stops: Vec<Stop>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    departure: Instant,
    stops: Vec<Stop>,
}

impl Landing {
    /// INFERRED: the flight ends at the next node. The client only asks the server
    /// (answer 654).
    fn shorten(&mut self, now: Instant) {
        let next = self.stops.iter().position(|stop| now < self.time_of(stop));
        if let Some(next) = next {
            self.stops.truncate(next + 1);
        }
    }

    fn time_of(&self, stop: &Stop) -> Instant {
        self.departure + Duration::from_secs_f64(stop.yards as f64 / YARDS_PER_SECOND)
    }

    /// The place of the landing, when its time has come.
    fn place_at(&self, now: Instant) -> Option<WorldPlace> {
        let last = self.stops.last()?;
        (self.time_of(last) <= now).then_some(last.place)
    }
}

/// Plans the landing of the flight that starts now.
pub(super) fn depart(sim: &mut SimState) {
    let selected = sim.taxi_map.selected_slot;
    let mut nodes = sim.taxi_map.nodes.iter();
    let node = nodes.find(|node| Some(node.slot_index) == selected);
    let flight = node.and_then(|node| node.flight.clone());
    let departure = sim.clock_now();
    sim.taxi_map.landing = flight.map(|Flight { stops }| Landing { departure, stops });
    sim.player.taxi_early_landing_requested = false;
}

/// Runs once a frame. INFERRED: the zone changes in the air, so its event comes before
/// `PLAYER_CONTROL_GAINED`.
pub(crate) fn land_when_due(state: &mut LuaState) -> LuaResult<()> {
    let zone_event = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        let is_early = sim.player.taxi_early_landing_requested;
        let Some(landing) = sim.taxi_map.landing.as_mut() else {
            return Ok(());
        };
        if is_early {
            landing.shorten(now);
        }
        let Some(place) = landing.place_at(now) else {
            return Ok(());
        };
        sim.taxi_map.landing = None;
        // The host can end a flight itself.
        if !std::mem::take(&mut sim.player.on_taxi) {
            return Ok(());
        }
        sim.player.taxi_early_landing_requested = false;
        move_player(&mut sim, &place)
    };
    if let Some(event) = zone_event {
        fire_named_event_state(state, event, &[]);
    }
    fire_named_event_state(state, "PLAYER_CONTROL_GAINED", &[]);
    Ok(())
}
