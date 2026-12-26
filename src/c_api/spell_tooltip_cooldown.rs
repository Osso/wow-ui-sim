//! The cooldown times that a spell tooltip shows. See `docs/specs/tooltip-spell-composition.md`.

use super::charge_state::{read_charge_state, time_to_next_charge};
use super::cooldown_duration::running_spell_cooldown;
use super::item_spell::item_cast::CastTimes;
use crate::lua_api::SimState;

/// Seconds of a cooldown, or of the recovery of one charge of a spell with more than one charge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SpellTime {
    Cooldown(f64),
    Recharge(f64),
}

/// The full time. INFERRED: the longest of the own cooldown, the category cooldown and the recovery
/// of a single charge. The global cooldown does not count.
pub(crate) fn total_time(sim: &SimState, spell_id: u32) -> SpellTime {
    let charges = read_charge_state(sim, Some(spell_id));
    let recharge = charges.map_or(0.0, |charges| charges.recharge_duration);
    if charges.is_some_and(|charges| charges.max_charges > 1) {
        return SpellTime::Recharge(recharge);
    }
    let times = CastTimes::of_spell(spell_id);
    let category_ms = if times.category > 0 {
        times.category_ms
    } else {
        0
    };
    let cooldown = f64::from(times.own_ms.max(category_ms)) / 1000.0;
    SpellTime::Cooldown(cooldown.max(recharge))
}

/// The time that is left, divided by the rate of the cooldown. VERIFIED on Mists (clean room answer
/// 242, item 4): the tooltip has one line, for the recharge below the maximum of charges or for the
/// cooldown. UNKNOWN: whether the global cooldown counts; it does not here.
pub(crate) fn time_left(sim: &SimState, spell_id: u32) -> Option<SpellTime> {
    if let Some((left, rate)) = time_to_next_charge(sim, spell_id) {
        return Some(SpellTime::Recharge(left / time_divisor(rate)));
    }
    let now = sim.clock_elapsed().as_secs_f64();
    let (start, duration) = running_spell_cooldown(sim, spell_id, now)?;
    // The simulator has no rate for a cooldown without charges.
    Some(SpellTime::Cooldown(start + duration - now))
}

/// INFERRED from the duration objects (clean room answer 222, A1): a rate of 0 calculates as 1.
fn time_divisor(rate: f64) -> f64 {
    if rate > 0.0 { rate } else { 1.0 }
}
