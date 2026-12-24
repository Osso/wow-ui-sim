//! `C_ChatInfo.GetNumReservedChatWindows`: the chat windows that the client keeps for itself.
//! `ChatInfoDocumentation.lua`: Retail 224, Forever 275, Mists/Era/Anniversary 175.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.ships_api_documentation() {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "GetNumReservedChatWindows",
        reserved_chat_windows,
    )
}

// INFERRED: the supplied count reserves the initial contiguous window indices.
fn reserved_chat_windows(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.chat_reserved_windows;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}
