//! Wrath item socketing globals over the `C_ItemSocketInfo` panel state.
//!
//! The reads are the `C_ItemSocketInfo` functions. The gem commands are those of
//! `crate::c_api::gem_socketing`, without a result.

use crate::c_api::container_socketing as panel;
use crate::c_api::gem_socketing;
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{table_get, table_set, table_set_static};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Globals that take and return what the `C_ItemSocketInfo` member does.
const SHARED_MEMBERS: [&str; 10] = [
    "GetNumSockets",
    "GetSocketTypes",
    "GetExistingSocketInfo",
    "GetExistingSocketLink",
    "GetNewSocketInfo",
    "GetNewSocketLink",
    "GetSocketItemInfo",
    "GetSocketItemRefundable",
    "GetSocketItemBoundTradeable",
    "HasBoundGemProposed",
];

type Function = fn(&mut LuaState) -> LuaResult<u32>;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    publish_shared_members(lua.state_mut());
    let actions: [(&str, Function); 5] = [
        ("SocketInventoryItem", panel::socket_inventory_item),
        ("SocketContainerItem", panel::socket_container_item),
        ("ClickSocketButton", click_socket_button),
        ("AcceptSockets", accept_sockets),
        ("CloseSocketInfo", close_socket_info),
    ];
    for (name, function) in actions {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

fn publish_shared_members(state: &mut LuaState) {
    let globals = Val::Table(state.global);
    let namespace = table_get(state, globals, "C_ItemSocketInfo");
    for name in SHARED_MEMBERS {
        let function = table_get(state, namespace, name);
        table_set_static(state, globals, name, function);
    }
}

fn click_socket_button(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    gem_socketing::propose_held_gem(state, index)?;
    Ok(0)
}

fn accept_sockets(state: &mut LuaState) -> LuaResult<u32> {
    gem_socketing::accept_gems(state)?;
    Ok(0)
}

fn close_socket_info(state: &mut LuaState) -> LuaResult<u32> {
    let root = ensure_socket_state_table(state);
    if !matches!(table_get(state, root, "isOpen"), Val::Bool(true)) {
        return Ok(0);
    }
    table_set(state, root, "isOpen", Val::Bool(false));
    let proposals = crate::lua_api::methods::create_table(state);
    table_set(state, root, "newSockets", proposals);
    dispatch_event_now(state, "SOCKET_INFO_CLOSE", &[])?;
    Ok(0)
}
