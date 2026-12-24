//! The cooldowns that a cast starts. See `docs/specs/spell-recovery.md`.

use crate::lua_api::SimState;
use crate::lua_api::game_data::SpellCooldownState;
use crate::spell_recovery::{
    category_cooldown, charge_recovery, hasted_global_cooldown_ms, own_cooldown_ms,
};

pub(super) fn start_global_cooldown(sim: &mut SimState, spell_id: u32) {
    let haste = sim.player.stats.haste_pct();
    if let Some(millis) = hasted_global_cooldown_ms(spell_id, haste).filter(|time| *time > 0.0) {
        let now = sim.clock_elapsed().as_secs_f64();
        sim.gcd = Some((now, millis / 1000.0));
    }
}

/// Start the cooldown of the spell, the recovery of its charge, and the cooldown of its category on
/// all spells of the category.
/// Gives false if the spell has no cooldown.
pub(crate) fn start_spell_cooldowns(sim: &mut SimState, spell_id: u32) -> bool {
    let spends_charge = start_charge_recovery(sim, spell_id);
    let own = own_cooldown_ms(spell_id);
    if own > 0 {
        start_cooldown(sim, spell_id, own);
    }
    let Some((millis, members)) = category_cooldown(spell_id) else {
        return own > 0 || spends_charge;
    };
    for member in members {
        start_cooldown(sim, member, millis);
    }
    true
}

/// Spend a charge. The charges come back one after the other.
fn start_charge_recovery(sim: &mut SimState, spell_id: u32) -> bool {
    let Some(charges) = charge_recovery(spell_id) else {
        return false;
    };
    let now = sim.clock_elapsed().as_secs_f64();
    let all_spent = now + f64::from(charges.max_charges) * charges.seconds;
    let full = sim
        .spell_charges_full_at
        .entry(charges.category)
        .or_insert(now);
    *full = (full.max(now) + charges.seconds).min(all_spent);
    true
}

/// Give all charges of the spell back.
pub(crate) fn restore_charges(sim: &mut SimState, spell_id: u32) {
    if let Some(charges) = charge_recovery(spell_id) {
        sim.spell_charges_full_at.remove(&charges.category);
    }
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
