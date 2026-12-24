//! The cooldowns that a cast starts. See `docs/specs/spell-recovery.md`.

use crate::c_api::charge_state::{read_charge_state, spend_charge};
use crate::lua_api::SimState;
use crate::lua_api::game_data::SpellCooldownState;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::spell_recovery::{category_cooldown, hasted_global_cooldown_ms, own_cooldown_ms};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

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
    let spends_charge = spend_charge(sim, spell_id);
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

/// INFERRED: `SPELL_UPDATE_CHARGES` follows `SPELL_UPDATE_COOLDOWN` after a cast.
pub(crate) fn publish_spent_charge(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let has_charges = read_charge_state(&borrow_state(state)?, Some(spell_id)).is_some();
    if has_charges {
        publish_charges(state);
    }
    Ok(())
}

/// The action button draws the count on the first event and the recovery on the second. INFERRED:
/// both are sent when a charge is spent and when one comes back.
pub(crate) fn publish_charges(state: &mut LuaState) {
    fire_named_event_state(state, "SPELL_UPDATE_CHARGES", &[]);
    fire_named_event_state(state, "ACTIONBAR_UPDATE_COOLDOWN", &[]);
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
