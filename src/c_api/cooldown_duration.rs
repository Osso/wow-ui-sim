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

pub(crate) fn select_cooldown_duration_times(
    sim: &SimState,
    spell_id: u32,
    now: f64,
    ignore_gcd: bool,
) -> (f64, f64) {
    let (start, duration) = if ignore_gcd {
        sim.spell_cooldowns
            .get(&spell_id)
            .filter(|cooldown| cooldown.start + cooldown.duration > now)
            .map(|cooldown| (cooldown.start, cooldown.duration))
            .unwrap_or((0.0, 0.0))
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
