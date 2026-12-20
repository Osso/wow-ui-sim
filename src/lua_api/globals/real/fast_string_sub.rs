//! Fast path for the common `string.sub(text, number, number)` call.
//!
//! Falls back to rilua's native implementation for coercions and errors so
//! the public Lua 5.1 contract (including messages) is unchanged.

use crate::lua_api::methods::{registry_get, table_get_static};
use crate::lua_bridge::table_set_leaf_rust_fn_static;
use rilua::stdlib::string::str_sub_leaf;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let string = table_get_static(state, Val::Table(state.global), "string");
    let Val::Table(string_ref) = string else {
        return Ok(());
    };
    table_set_leaf_rust_fn_static(state, string_ref, "sub", str_sub_leaf)?;
    let secure = registry_get(state, "__secureenv");
    if let Val::Table(secure_ref) = secure {
        let secure_string = table_get_static(state, Val::Table(secure_ref), "string");
        if let Val::Table(secure_string_ref) = secure_string {
            table_set_leaf_rust_fn_static(state, secure_string_ref, "sub", str_sub_leaf)?;
        }
    }
    Ok(())
}
