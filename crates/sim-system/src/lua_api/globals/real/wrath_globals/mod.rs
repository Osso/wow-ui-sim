//! Wrath globals over models that other clients reach through `C_*` or modern globals.
//!
//! A reader here keeps no state. It takes the arguments and gives the return order of the
//! Wrath FrameXML consumer. Each panel group has one file with its own tables.

use sim_base::lua_api::globals::real::wrath_globals::Aliases;
use sim_base::lua_api::globals::real::wrath_globals::Functions;
pub(super) use sim_base::lua_api::globals::real::wrath_globals::flag;
pub mod bindings;
pub mod character;
pub mod interface_options;
pub mod knowledge_base;
pub mod standard_names;
pub mod video_options;
pub mod world_trade;
pub(crate) use world_trade::shown_ui_map;

use crate::lua_api::methods::table_get;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

pub fn register_group(
    lua: &mut rilua::Lua,
    functions: Functions,
    aliases: Aliases,
) -> LuaResult<()> {
    for &(name, function) in functions {
        LuaApiMut::register_function(lua, name, function)?;
    }
    for &(name, namespace, member) in aliases {
        let table = lua.get_global_val(namespace);
        let function = table_get(lua.state_mut(), table, member);
        if matches!(function, Val::Nil) {
            return Err(runtime_error(format!(
                "{name}: {namespace}.{member} is not registered"
            )));
        }
        lua.set_global_val(name, function)?;
    }
    Ok(())
}

/// Wrath option panels pass "1" and "0". Lua takes "0" as true, the setters must not.
pub fn flag_argument(state: &LuaState, value: Val) -> bool {
    match value {
        Val::Num(number) => number != 0.0,
        Val::Str(text) => state
            .gc
            .string_arena
            .get(text)
            .is_some_and(|text| text.data() != b"0"),
        other => other.is_truthy(),
    }
}
