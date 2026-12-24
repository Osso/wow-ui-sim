//! The local reasons to refuse a cast after its target is valid: cooldown, power and range.
//! VERIFIED on Retail and Mists (clean room answer 119): each selects `UNIT_SPELLCAST_FAILED`.
//! See `docs/specs/spell-cast-times.md`.

use crate::c_api::action_usability::ActionUsability;
use crate::c_api::spell_affordability::{applicable_costs, can_pay, power_pool};
use crate::lua_api::SimState;
use crate::lua_api::game_data::{self, SpellTargetType};
use sim_input::TargetInfo;

pub(super) fn cast_is_ready(sim: &SimState, spell_id: u32, target: Option<&TargetInfo>) -> bool {
    !is_on_cooldown(sim, spell_id)
        && !power_is_short(sim, spell_id)
        && !target.is_some_and(|unit| is_out_of_range(sim, spell_id, unit))
}

/// The simulator has no recovery category: a spell with a cast time or with a target unit starts
/// the global cooldown and waits for it.
pub(super) fn uses_global_cooldown(spell_id: u32) -> bool {
    super::cast_time_ms_for_spell(spell_id) > 0
        || game_data::spell_target_type(spell_id) != SpellTargetType::SelfOnly
}

fn is_on_cooldown(sim: &SimState, spell_id: u32) -> bool {
    let now = sim.clock_elapsed().as_secs_f64();
    let global = sim
        .gcd
        .is_some_and(|(start, duration)| start + duration > now);
    if global && uses_global_cooldown(spell_id) {
        return true;
    }
    let has_charge = sim
        .spell_charges
        .get(&spell_id)
        .is_some_and(|charges| charges.current_charges > 0);
    !has_charge
        && sim
            .spell_cooldowns
            .get(&spell_id)
            .is_some_and(|cooldown| cooldown.start + cooldown.duration > now)
}

/// A power type without a pool in the simulator (Holy Power) does not refuse the cast.
fn power_is_short(sim: &SimState, spell_id: u32) -> bool {
    sim.spell_action_usability.get(&spell_id) == Some(&ActionUsability::InsufficientPower)
        || applicable_costs(sim, spell_id)
            .any(|cost| power_pool(sim, cost.power_type).is_some_and(|pool| !can_pay(pool, cost)))
}

/// Only a supplied range fact refuses a cast.
#[cfg(feature = "action-spell-range")]
fn is_out_of_range(sim: &SimState, spell_id: u32, unit: &TargetInfo) -> bool {
    sim.action_spell_ranges
        .get(&spell_id)
        .filter(|range| range.has_range_requirements)
        .is_some_and(|range| range.in_range_by_guid.get(&unit.guid) == Some(&false))
}

#[cfg(not(feature = "action-spell-range"))]
fn is_out_of_range(_sim: &SimState, _spell_id: u32, _unit: &TargetInfo) -> bool {
    false
}
