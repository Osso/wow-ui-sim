//! Legacy quest-target query backed by the current pending spell's supplied flags.
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn can_target_quest(state: &mut LuaState) -> LuaResult<u32> {
    let can_target = borrow_state(state)?.pending_target_spell.can_target_quest();
    state.push(Val::Bool(can_target));
    Ok(1)
}
