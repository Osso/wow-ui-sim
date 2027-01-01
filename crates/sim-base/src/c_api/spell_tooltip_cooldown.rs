//! The cooldown times that a spell tooltip shows. VERIFIED on Retail and Mists (clean room answer
//! 314, C to F). See `docs/specs/tooltip-spell-composition.md`.

use super::charge_state::spent_charge_recovery;
use super::charge_state::time_to_next_charge;
use super::cooldown_duration::select_cooldown_duration_times;
use crate::lua_api::SimState;

/// The seconds in the two rows that count down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimesLeft {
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
pub fn times_left(sim: &SimState, spell_id: u32, is_link: bool) -> TimesLeft {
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
pub fn time_divisor(rate: f64) -> f64 {
    if rate > 0.0 { rate } else { 1.0 }
}
