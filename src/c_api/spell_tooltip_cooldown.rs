//! The cooldown times that a spell tooltip shows. VERIFIED on Retail and Mists (clean room answer
//! 314, C to F). See `docs/specs/tooltip-spell-composition.md`.

use super::charge_state::{read_charge_state, spent_charge_recovery, time_to_next_charge};
use super::cooldown_duration::select_cooldown_duration_times;
use crate::lua_api::SimState;
use crate::spell_recovery::base_cooldown_ms;

/// Seconds of the longest time: of a cooldown, or of the recovery of one charge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TotalTime {
    Cooldown(f64),
    Recharge(f64),
}

/// The full time without the global cooldown. The recovery of the only charge counts as a cooldown.
pub(crate) fn total_time(sim: &SimState, spell_id: u32) -> TotalTime {
    let cooldown = f64::from(base_cooldown_ms(spell_id).0) / 1000.0;
    let Some(charges) = read_charge_state(sim, Some(spell_id)) else {
        return TotalTime::Cooldown(cooldown);
    };
    let recharge = charges.recharge_duration / time_divisor(charges.charge_mod_rate);
    if recharge > cooldown && charges.max_charges > 1 {
        TotalTime::Recharge(recharge)
    } else {
        TotalTime::Cooldown(cooldown.max(recharge))
    }
}

/// The seconds in the two rows that count down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TimesLeft {
    /// Until the next charge.
    pub recharge: Option<f64>,
    /// Until the last cooldown ends: of the spell, its charges or the global cooldown.
    pub cooldown: Option<f64>,
}

impl TimesLeft {
    pub(crate) fn is_running(self) -> bool {
        self.recharge.is_some() || self.cooldown.is_some()
    }
}

/// The link of a spell has no row for the cooldown.
pub(crate) fn times_left(sim: &SimState, spell_id: u32, is_link: bool) -> TimesLeft {
    let recharge = time_to_next_charge(sim, spell_id).map(|(left, rate)| left / time_divisor(rate));
    let cooldown = if is_link {
        None
    } else {
        cooldown_left(sim, spell_id)
    };
    TimesLeft { recharge, cooldown }
}

/// None when no charge is left and the next charge ends the cooldown: the recharge shows it.
/// INFERRED: a running global cooldown counts.
fn cooldown_left(sim: &SimState, spell_id: u32) -> Option<f64> {
    let now = sim.clock_elapsed().as_secs_f64();
    let end = |(start, duration): (f64, f64)| start + duration;
    let last_end = end(select_cooldown_duration_times(sim, spell_id, now, false));
    let is_recharge = spent_charge_recovery(sim, spell_id).map(end) == Some(last_end);
    let left = last_end - now;
    // The simulator has no rate for a cooldown without charges.
    (left > 0.0 && !is_recharge).then_some(left)
}

/// INFERRED from the duration objects (clean room answer 222, A1): a rate of 0 calculates as 1.
fn time_divisor(rate: f64) -> f64 {
    if rate > 0.0 { rate } else { 1.0 }
}
