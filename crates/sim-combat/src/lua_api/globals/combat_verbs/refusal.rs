//! The local reasons to refuse a cast after its target is valid: cooldown, power and range.
//! VERIFIED on Retail and Mists (clean room answer 119): each selects `UNIT_SPELLCAST_FAILED`.
//! See `docs/specs/spell-cast-times.md`.

use crate::c_api::action_usability::ActionUsability;
use crate::c_api::spell_affordability::lacks_power;
use crate::lua_api::SimState;
use crate::lua_api::game_data::CastRequest;
pub(super) use sim_base::lua_api::globals::combat_verbs::refusal::fits_queue;
pub(super) use sim_base::lua_api::globals::combat_verbs::refusal::remaining_cast;
pub(super) use sim_base::lua_api::globals::combat_verbs::refusal::remaining_cooldown;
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

fn is_obstructed(sim: &SimState, spell_id: u32, target: Option<&TargetInfo>) -> bool {
    power_is_short(sim, spell_id) || target.is_some_and(|unit| is_out_of_range(sim, spell_id, unit))
}

fn power_is_short(sim: &SimState, spell_id: u32) -> bool {
    sim.spell_action_usability.get(&spell_id) == Some(&ActionUsability::InsufficientPower)
        || lacks_power(sim, spell_id)
}

/// Only a supplied range fact refuses a cast.
#[cfg(feature = "action-spell-range")]
pub fn is_out_of_range(sim: &SimState, spell_id: u32, unit: &TargetInfo) -> bool {
    crate::c_api::action_spell_range::supplied_range(sim, spell_id, &unit.guid) == Some(false)
}

#[cfg(not(feature = "action-spell-range"))]
pub fn is_out_of_range(_sim: &SimState, _spell_id: u32, _unit: &TargetInfo) -> bool {
    false
}
