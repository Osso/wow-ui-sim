//! The local reasons to refuse a cast after its target is valid: cooldown, power and range.
//! VERIFIED on Retail and Mists (clean room answer 119): each selects `UNIT_SPELLCAST_FAILED`.
//! See `docs/specs/spell-cast-times.md`.

use crate::c_api::action_usability::ActionUsability;
use crate::c_api::cooldown_duration::{global_cooldown_of, running_spell_cooldown};
use crate::c_api::item_spell::item_cast::running_item_cooldown;
use crate::c_api::spell_affordability::lacks_power;
use crate::lua_api::SimState;
use crate::lua_api::game_data::CastRequest;
use sim_input::TargetInfo;

pub(super) fn cast_is_ready(
    sim: &SimState,
    request: &CastRequest,
    target: Option<&TargetInfo>,
) -> bool {
    remaining_cooldown(sim, request) <= 0.0 && !is_obstructed(sim, request.spell_id, target)
}

/// Only a cooldown that ends inside the queue window stops the cast. An item does not wait: the
/// check of its cooldown does not read the window (clean room answer 306, A).
pub(super) fn cast_can_wait(
    sim: &SimState,
    request: &CastRequest,
    target: Option<&TargetInfo>,
) -> bool {
    request.item.is_none()
        && cooldown_fits_queue(sim, request)
        && !is_obstructed(sim, request.spell_id, target)
}

pub(super) fn cooldown_fits_queue(sim: &SimState, request: &CastRequest) -> bool {
    fits_queue(sim, remaining_cooldown(sim, request))
}

/// Whether a time in seconds is over inside the queue window.
pub(super) fn fits_queue(sim: &SimState, seconds: f64) -> bool {
    let window = crate::c_api::c_spell::spell_queue_window_ms(sim).unwrap_or(0.0);
    seconds * 1000.0 <= window
}

/// The seconds until the running cast is over. A channel does not count: a new cast ends it. The Auto
/// Attack marker is not a spell.
pub(super) fn remaining_cast(sim: &SimState) -> f64 {
    let now = sim.clock_elapsed().as_secs_f64();
    sim.casting
        .as_ref()
        .filter(|cast| cast.spell_id != 0)
        .map_or(0.0, |cast| (cast.end_time() - now).max(0.0))
}

fn is_obstructed(sim: &SimState, spell_id: u32, target: Option<&TargetInfo>) -> bool {
    power_is_short(sim, spell_id) || target.is_some_and(|unit| is_out_of_range(sim, spell_id, unit))
}

/// The seconds until the global cooldown and the cooldown of the spell or of the item are over.
pub(super) fn remaining_cooldown(sim: &SimState, request: &CastRequest) -> f64 {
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

fn power_is_short(sim: &SimState, spell_id: u32) -> bool {
    sim.spell_action_usability.get(&spell_id) == Some(&ActionUsability::InsufficientPower)
        || lacks_power(sim, spell_id)
}

/// Only a supplied range fact refuses a cast.
#[cfg(feature = "action-spell-range")]
pub(super) fn is_out_of_range(sim: &SimState, spell_id: u32, unit: &TargetInfo) -> bool {
    crate::c_api::action_spell_range::supplied_range(sim, spell_id, &unit.guid) == Some(false)
}

#[cfg(not(feature = "action-spell-range"))]
pub(super) fn is_out_of_range(_sim: &SimState, _spell_id: u32, _unit: &TargetInfo) -> bool {
    false
}
