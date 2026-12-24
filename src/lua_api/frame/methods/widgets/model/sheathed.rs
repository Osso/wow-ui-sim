//! The weapon state of a dressed model: `SetSheathed` and `GetSheathed`. Without 3D rendering it is
//! only stored.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn get_sheathed(state: &mut LuaState) -> LuaResult<u32> {
    let model = frame_id_from_stack(state, 1)?;
    let sheathed = borrow_state(state)?
        .widgets
        .get(model)
        .is_some_and(|frame| frame.model_state().sheathed);
    state.push(Val::Bool(sheathed));
    Ok(1)
}

/// The documented default of the argument is false.
pub(super) fn set_sheathed(state: &mut LuaState) -> LuaResult<u32> {
    let model = frame_id_from_stack(state, 1)?;
    let sheathed = matches!(stack_val(state, 2), Val::Bool(true));
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(model) {
        frame.model_state_mut().sheathed = sheathed;
    }
    Ok(0)
}
