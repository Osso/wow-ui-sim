//! Legacy Battle.net block-list queries for the FriendsFrame ignore window.
//! R88eh: one-based rows, identifier-backed selection, and native invalid-index errors.

use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// An account ID argument; hyperlinks pass it as a string.
pub fn account_id(state: &LuaState) -> LuaResult<i32> {
    let value = stack_val(state, 1);
    if matches!(value, Val::Str(_)) {
        return val_to_string(state, value)
            .and_then(|name| name.parse().ok())
            .ok_or_else(|| rilua::runtime_error("invalid Battle.net account ID"));
    }
    i32::from_stack(state, 1)
}
