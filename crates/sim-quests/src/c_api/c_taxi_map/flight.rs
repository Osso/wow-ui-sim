use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_taxi_map::flight::Flight;
pub use sim_base::c_api::c_taxi_map::flight::Landing;
pub(super) use sim_base::c_api::c_taxi_map::flight::Stop;

use crate::c_api::c_map::move_player;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;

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
pub fn land_when_due(state: &mut LuaState) -> LuaResult<()> {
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
