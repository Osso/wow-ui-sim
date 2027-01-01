use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn set_pending(state: &mut LuaState, pending: bool) -> LuaResult<bool> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = sim.pet.move_to_pending != pending;
        sim.pet.move_to_pending = pending;
        sim.pet.move_to_screen_click_started = false;
        changed
    };
    if changed {
        // PetInfoDocumentation declares this event synchronous, with one bool.
        fire_named_event_state(
            state,
            "PET_ORDER_MOVE_TO_PENDING_CHANGED",
            &[Val::Bool(pending)],
        );
    }
    Ok(changed)
}

pub fn begin_move_to(state: &mut LuaState) -> LuaResult<()> {
    // Reuse the summoned-pet identity used by GetPetIcon/PetAssistMode.
    if borrow_state(state)?.pet.icon.is_some() {
        set_pending(state, true)?;
    }
    Ok(())
}

/// Inferred cancellation policy: selected gamepad Back and Escape both use
/// SpellStopTargeting. Native pet-specific cancellation parity is unverified.
pub fn cancel_move_to(state: &mut LuaState) -> LuaResult<bool> {
    set_pending(state, false)
}
