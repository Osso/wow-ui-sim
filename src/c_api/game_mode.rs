//! Lua adapter for the standard game mode predicate.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn is_standard(state: &mut LuaState) -> LuaResult<u32> {
    let mode = borrow_state(state)?.game_rules.active_game_mode;
    state.push(Val::Bool(sim_game_rules::is_standard(mode)));
    Ok(1)
}
