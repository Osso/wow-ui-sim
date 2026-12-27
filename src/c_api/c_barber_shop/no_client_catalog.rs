//! Clients without a customization catalog: the barber stores the choices as they are.

use crate::lua_api::methods::borrow_state_mut;
use rilua::{LuaResult, vm::state::LuaState};

pub(super) fn publish(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub(super) fn choose(
    _state: &mut LuaState,
    _target: (i32, i32),
    _by_player: bool,
) -> LuaResult<Option<bool>> {
    Ok(None)
}

pub(super) fn randomize(_state: &mut LuaState) -> LuaResult<()> {
    Ok(())
}

pub(super) fn forget_choices(_state: &mut LuaState) -> LuaResult<()> {
    Ok(())
}

pub(super) fn mark_choice_seen(state: &mut LuaState, choice: i32) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.barber_shop.marked_choices.insert(choice);
    Ok(0)
}

/// The choices of an option are not known here.
pub(super) fn mark_option_seen(_state: &mut LuaState, _option: i32) -> LuaResult<u32> {
    Ok(0)
}
