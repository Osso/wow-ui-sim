use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::ammo_slot::is_enabled;

pub(super) fn ammo_needed(state: &mut LuaState) -> LuaResult<u32> {
    let needed = is_enabled(&*borrow_state(state)?);
    state.push(Val::Bool(needed));
    Ok(1)
}
