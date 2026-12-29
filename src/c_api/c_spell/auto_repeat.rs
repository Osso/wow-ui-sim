//! The active auto repeat, as Auto Shot and Shoot. The client table has the flag of each such spell.
//! Its shots are not modelled. See `docs/specs/spell-targeting-cursor.md`.

use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::spell_lookup;
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::spell_table::SpellFlag;

#[cfg(not(feature = "client-wrath"))]
pub(super) fn is_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = super::read_strict_spell_argument(state, "C_Spell.IsAutoRepeatSpell")?;
    let active = borrow_state(state)?.ranged_slot.active_repeat_spell;
    state.push(Val::Bool(active.is_some() && spell == active));
    Ok(1)
}

/// PTR and Forever document it. The documentation of Retail 12.1.5 does not have it.
#[cfg(modern_retail_api)]
pub(super) fn cancel_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let cancelled = stop_auto_repeat(state)?;
    state.push(Val::Bool(cancelled));
    Ok(1)
}

fn stop_auto_repeat(state: &mut LuaState) -> LuaResult<bool> {
    let stopped = {
        let mut sim = borrow_state_mut(state)?;
        sim.player.present && sim.ranged_slot.active_repeat_spell.take().is_some()
    };
    if stopped {
        dispatch_event_now(state, "STOP_AUTOREPEAT_SPELL", &[])?;
    }
    Ok(stopped)
}

/// Stop the auto repeat if it is that of the spell. Returns whether it stopped.
pub(crate) fn stop_if_active(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    let active = borrow_state(state)?.ranged_slot.active_repeat_spell;
    Ok(active == Some(spell_id) && stop_auto_repeat(state)?)
}

/// A change from one spell to another sends a second START without a STOP, and the spell that is
/// already active sends nothing. VERIFIED on Forever and Mists (clean room answer 335, 1d).
pub(crate) fn start_auto_repeat(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let previous = borrow_state_mut(state)?
        .ranged_slot
        .active_repeat_spell
        .replace(spell_id);
    if previous != Some(spell_id) {
        dispatch_event_now(state, "START_AUTOREPEAT_SPELL", &[])?;
    }
    Ok(())
}

/// A client without the cursor rules has another cast order, which has no auto repeat here.
pub(crate) fn can_repeat(id: u32) -> bool {
    targeting_cursor::HAS_CURSOR && spell_lookup::has_flag(id, SpellFlag::AutoRepeat)
}
