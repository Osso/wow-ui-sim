use crate::c_api::cooldown_duration::{global_cooldown_of, running_spell_cooldown};
use crate::c_api::item_spell::item_cast::running_item_cooldown;
use crate::lua_api::SimState;
use crate::lua_api::game_data::CastRequest;

/// Whether a time in seconds is over inside the queue window.
pub fn fits_queue(sim: &SimState, seconds: f64) -> bool {
    let window = crate::c_api::c_spell::spell_queue_window_ms(sim).unwrap_or(0.0);
    seconds * 1000.0 <= window
}

/// The seconds until the running cast is over. A channel does not count: a new cast ends it. The Auto
/// Attack marker is not a spell.
pub fn remaining_cast(sim: &SimState) -> f64 {
    let now = sim.clock_elapsed().as_secs_f64();
    sim.casting
        .as_ref()
        .filter(|cast| cast.spell_id != 0)
        .map_or(0.0, |cast| (cast.end_time() - now).max(0.0))
}

/// The seconds until the global cooldown and the cooldown of the spell or of the item are over.
pub fn remaining_cooldown(sim: &SimState, request: &CastRequest) -> f64 {
    let spell_id = request.spell_id;
    let now = sim.clock_elapsed().as_secs_f64();
    let running = match &request.item {
        Some(item) => [running_item_cooldown(sim, item.item_id), None],
        None => [
            global_cooldown_of(sim, spell_id),
            running_spell_cooldown(sim, spell_id, now),
        ],
    };
    running
        .into_iter()
        .flatten()
        .map(|(start, duration)| start + duration - now)
        .fold(0.0, f64::max)
}
