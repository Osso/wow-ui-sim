//! Client identity and expansion globals.
//!
//! Values come from the pinned client profile and generated global strings. Native value parity is INFERRED R88g9 unless a
//! source comment states otherwise.

use crate::client_profile::ACTIVE;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn account_expansion_level(state: &LuaState) -> LuaResult<i32> {
    // Simulator choice: unless supplied, the logged-in account owns the highest
    // expansion of the client, whatever level the client shows.
    let account_level = crate::lua_api::methods::borrow_state(state)?.account_expansion_level;
    Ok(account_level.unwrap_or(ACTIVE.current_expansion_level()))
}
