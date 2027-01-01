use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn stop_auto_repeat(state: &mut LuaState) -> LuaResult<bool> {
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
pub fn stop_if_active(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    let active = borrow_state(state)?.ranged_slot.active_repeat_spell;
    Ok(active == Some(spell_id) && stop_auto_repeat(state)?)
}
