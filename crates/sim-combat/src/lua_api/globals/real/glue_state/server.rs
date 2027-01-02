//! R88ad.8 Glue connection, realm, expansion and first-display reads.
//! None of these getters inspects Lua arguments or writes state.

use crate::lua_api::methods::{borrow_state, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::c_api::c_login::is_connected_to_wow;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let globals: [(&str, RustFn); 4] = [
        ("GetServerName", get_server_name),
        ("IsConnectedToServer", is_connected_to_server),
        ("GetMinimumExpansionLevel", get_minimum_expansion_level),
        ("WasScreenFirstDisplayed", was_screen_first_displayed),
    ];
    for (name, function) in globals {
        LuaApiMut::register_function(state, name, function)?;
    }
    Ok(())
}

/// Zero values without a connection to a realm; otherwise the name, both
/// configuration Booleans, the additional Boolean and the realm number.
fn get_server_name(state: &mut LuaState) -> LuaResult<u32> {
    if !is_connected_to_wow(state)? {
        return Ok(0);
    }
    let server = borrow_state(state)?.glue_state.server.clone();
    let name = create_string(state, server.realm_name());
    let (first, second) = server.config.unwrap_or_default();
    let additional = server.config.is_some() && server.additional_connection_flag;
    state.push(name);
    state.push(Val::Bool(first));
    state.push(Val::Bool(second));
    state.push(Val::Bool(additional));
    state.push(Val::Num(f64::from(server.realm_number())));
    Ok(5)
}

fn is_connected_to_server(state: &mut LuaState) -> LuaResult<u32> {
    let connected = is_connected_to_wow(state)?;
    state.push(Val::Bool(connected));
    Ok(1)
}

fn get_minimum_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = borrow_state(state)?.glue_state.minimum_expansion_level;
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

fn was_screen_first_displayed(state: &mut LuaState) -> LuaResult<u32> {
    let displayed = borrow_state(state)?.screen_first_display_state == 2;
    state.push(Val::Bool(displayed));
    Ok(1)
}
