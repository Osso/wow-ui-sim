//! The end of a flight. See `docs/specs/classic-flight-master.md`.
use std::time::{Duration, Instant};

use rilua::LuaResult;
use rilua::vm::state::LuaState;

use crate::c_api::c_map::{WorldPlace, move_player};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;

/// INFERRED: flight times measured by players over the length of the path; the client has
/// no speed in its tables.
const YARDS_PER_SECOND: f64 = 30.0;

/// The way to a node.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub(super) yards: u64,
    pub(super) destination: WorldPlace,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    at: Instant,
    destination: WorldPlace,
}

/// Plans the landing of the flight that starts now.
pub(super) fn depart(sim: &mut SimState) {
    let selected = sim.taxi_map.selected_slot;
    let mut nodes = sim.taxi_map.nodes.iter();
    let node = nodes.find(|node| Some(node.slot_index) == selected);
    let landing = node.and_then(|node| node.flight.as_ref()).map(|flight| {
        let duration = Duration::from_secs_f64(flight.yards as f64 / YARDS_PER_SECOND);
        Landing {
            at: sim.clock_now() + duration,
            destination: flight.destination,
        }
    });
    sim.taxi_map.landing = landing;
}

/// Runs once a frame. INFERRED: the zone changes in the air, so its event comes before
/// `PLAYER_CONTROL_GAINED`.
pub(crate) fn land_when_due(state: &mut LuaState) -> LuaResult<()> {
    let zone_event = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        let Some(landing) = sim.taxi_map.landing.take_if(|landing| landing.at <= now) else {
            return Ok(());
        };
        // The host can end a flight itself.
        if !std::mem::take(&mut sim.player.on_taxi) {
            return Ok(());
        }
        sim.player.taxi_early_landing_requested = false;
        move_player(&mut sim, &landing.destination)
    };
    if let Some(event) = zone_event {
        fire_named_event_state(state, event, &[]);
    }
    fire_named_event_state(state, "PLAYER_CONTROL_GAINED", &[]);
    Ok(())
}
