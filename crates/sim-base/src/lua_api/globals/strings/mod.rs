//! UI string registration for the rilua global surface.

pub mod string_data;

use crate::loader::helpers::resolve_lua_escapes;
use crate::lua_api::methods::create_string;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::global_string_flags;

/// The text of a GlobalStrings row for a message of the client itself, also of a row that is no Lua
/// global on this screen. INFERRED: a Lua program that changes the global does not change it. Wrath
/// and the historical Retail epochs have no flags; there the Lua global has the text.
pub fn client_string(state: &mut LuaState, name: &str) -> rilua::LuaResult<Val> {
    if !global_string_flags::has_flags() {
        return Ok(crate::c_api::global_val(state, name));
    }
    let text = crate::global_strings::get_global_string(name)
        .ok_or_else(|| rilua::runtime_error(format!("GlobalStrings has no row {name}")))?;
    Ok(create_string(state, &resolve_lua_escapes(text)))
}
