//! The cooldowns that a cast starts. See `docs/specs/spell-recovery.md`.

use crate::lua_api::SimState;
use crate::lua_api::game_data::SpellCooldownState;
use crate::spell_recovery::{category_cooldown, global_cooldown_ms, own_cooldown_ms};

pub(super) fn start_global_cooldown(sim: &mut SimState, spell_id: u32) {
    if let Some(millis) = global_cooldown_ms(spell_id).filter(|millis| *millis > 0) {
        let now = sim.clock_elapsed().as_secs_f64();
        sim.gcd = Some((now, f64::from(millis) / 1000.0));
    }
}

/// Start the cooldown of the spell, and that of its category on all spells of the category.
/// Gives false if the spell has no cooldown.
pub(crate) fn start_spell_cooldowns(sim: &mut SimState, spell_id: u32) -> bool {
    let own = own_cooldown_ms(spell_id);
    if own > 0 {
        start_cooldown(sim, spell_id, own);
    }
    let Some((millis, members)) = category_cooldown(spell_id) else {
        return own > 0;
    };
    for member in members {
        start_cooldown(sim, member, millis);
    }
    true
}

/// A running cooldown that ends later stays.
fn start_cooldown(sim: &mut SimState, spell_id: u32, millis: u32) {
    let start = sim.clock_elapsed().as_secs_f64();
    let duration = f64::from(millis) / 1000.0;
    let ends_later = sim
        .spell_cooldowns
        .get(&spell_id)
        .is_some_and(|running| running.start + running.duration > start + duration);
    if !ends_later {
        sim.spell_cooldowns
            .insert(spell_id, SpellCooldownState { start, duration });
    }
}
