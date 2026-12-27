//! Whether an action slot shows an auto repeat: the active one of the player, or a supplied slot.

use crate::c_api::action_macros::{MacroTarget, action_target};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// The slot was supplied, or its spell, its item or the result of its macro is the active auto
/// repeat. INFERRED for a macro and an item.
pub(crate) fn is_active(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let active = {
        let sim = borrow_state(state)?;
        if sim.action_repeat_active_slots.contains(&slot) {
            return Ok(true);
        }
        sim.ranged_slot.active_repeat_spell
    };
    if active.is_none() {
        return Ok(false);
    }
    Ok(action_target(state, slot)?.and_then(MacroTarget::spell) == active)
}

/// Supply state only; callers explicitly dispatch start/stop/state events.
pub(crate) fn set_active_admin(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if slot == 0 {
        return Err(runtime_error(
            "repeat-active input requires a positive action slot",
        ));
    }
    let Val::Bool(active) = stack_val(state, 2) else {
        return Err(runtime_error("repeat-active input requires a boolean"));
    };
    let mut sim = borrow_state_mut(state)?;
    if active {
        sim.action_repeat_active_slots.insert(slot);
    } else {
        sim.action_repeat_active_slots.remove(&slot);
    }
    Ok(0)
}
