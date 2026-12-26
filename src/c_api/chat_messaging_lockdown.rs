//! `C_ChatInfo.InChatMessagingLockdown` and the `A_Admin` input that drives it.
//! No producer or policy is modeled: the restriction is the supplied boolean.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "InChatMessagingLockdown",
        in_chat_messaging_lockdown,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetChatMessagingLockdown", set_chat_messaging_lockdown)
}

fn in_chat_messaging_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    state.push(Val::Bool(restricted));
    Ok(1)
}

fn set_chat_messaging_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(restricted) = stack_val(state, 1) else {
        return Err(runtime_error("SetChatMessagingLockdown: expected boolean"));
    };
    borrow_state_mut(state)?.chat_messaging_lockdown = restricted;
    Ok(0)
}
