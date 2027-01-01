//! The cooldown times that a spell tooltip shows. VERIFIED on Retail and Mists (clean room answer
//! 314, C to F). See `docs/specs/tooltip-spell-composition.md`.

use super::charge_state::read_charge_state;
use crate::lua_api::SimState;
use crate::spell_recovery::base_cooldown_ms;
use sim_base::c_api::spell_tooltip_cooldown::time_divisor;

/// Seconds of the longest time: of a cooldown, or of the recovery of one charge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TotalTime {
    Cooldown(f64),
    Recharge(f64),
}

/// The full time without the global cooldown. The recovery of the only charge counts as a cooldown.
pub fn total_time(sim: &SimState, spell_id: u32) -> TotalTime {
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
