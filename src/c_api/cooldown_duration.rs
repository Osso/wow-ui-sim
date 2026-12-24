//! Shared cooldown-duration selection; interval policies are simulator inferences.

use crate::lua_api::SimState;
use crate::lua_api::globals::action_bar_api::spell_cooldown_times;
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) fn read_ignore_gcd(state: &LuaState, index: i32) -> bool {
    cfg!(feature = "retail-12-0-5") && matches!(stack_val(state, index), Val::Bool(true))
}

/// Action/book flags use the cached AllowedWhenUntainted argument policy.
pub(crate) fn read_untainted_ignore_gcd(state: &LuaState, index: i32) -> rilua::LuaResult<bool> {
    if !cfg!(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever"
    )) {
        return Ok(false);
    }
    let input = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    // Inferred compatibility: retain the existing true-only rule for public values.
    Ok(matches!(input, Val::Bool(true)))
}

/// The start and the duration of the global cooldown for a spell that waits for it.
pub(crate) fn global_cooldown_of(sim: &SimState, spell_id: u32) -> Option<(f64, f64)> {
    sim.gcd
        .filter(|_| crate::spell_recovery::global_cooldown_ms(spell_id).is_some())
}

/// The start and the duration of the running cooldown of the spell, without the global cooldown.
/// VERIFIED on Retail (clean room answer 147, item 5): the charge recovery counts when all charges
/// are spent, also with one charge, and it wins if it does not end before the other cooldown.
pub(crate) fn running_spell_cooldown(
    sim: &SimState,
    spell_id: u32,
    now: f64,
) -> Option<(f64, f64)> {
    let cooldown = sim.spell_cooldowns.get(&spell_id);
    cooldown
        .map(|cooldown| (cooldown.start, cooldown.duration))
        .into_iter()
        .chain(spent_charge_recovery(sim, spell_id, now))
        .filter(|(start, duration)| start + duration > now)
        .max_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)))
}

/// The recovery that gives the first charge back after all charges are spent.
fn spent_charge_recovery(sim: &SimState, spell_id: u32, now: f64) -> Option<(f64, f64)> {
    /// A charge that is left gives a recovery that ends now, but for the rounding.
    const ROUNDING_SECONDS: f64 = 1e-6;

    let charges = crate::spell_recovery::charge_recovery(spell_id)?;
    let full_at = sim.spell_charges_full_at.get(&charges.category)?;
    let start = full_at - f64::from(charges.max_charges) * charges.seconds;
    (start + charges.seconds > now + ROUNDING_SECONDS).then_some((start, charges.seconds))
}

pub(crate) fn select_cooldown_duration_times(
    sim: &SimState,
    spell_id: u32,
    now: f64,
    ignore_gcd: bool,
) -> (f64, f64) {
    let (start, duration) = if ignore_gcd {
        running_spell_cooldown(sim, spell_id, now).unwrap_or((0.0, 0.0))
    } else {
        spell_cooldown_times(sim, spell_id, now)
    };
    let inactive = start <= 0.0 || duration <= 0.0;
    if cfg!(feature = "retail-12-0-5") && inactive {
        (0.0, 0.0)
    } else {
        (start, duration)
    }
}
