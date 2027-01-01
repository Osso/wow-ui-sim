use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn set_cursor_visibility(state: &mut LuaState, visible: bool) -> LuaResult<()> {
    borrow_state_mut(state)?.forever_startup.cursor_hidden = !visible;
    Ok(())
}
