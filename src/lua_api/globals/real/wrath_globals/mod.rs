//! Wrath globals over models that other clients reach through `C_*` or modern globals.
//!
//! A reader here keeps no state. It takes the arguments and gives the return order of the
//! Wrath FrameXML consumer. Each panel group has one file with its own tables.

mod bindings;
mod character;
mod equipment_sets;
mod interface_options;
pub(crate) mod macros;
mod quest_actions;
mod quest_log;
mod quest_rewards;
mod quest_timers;
mod reputation;
pub(crate) mod roster_events;
mod social;
mod social_guild;
mod social_quest;
mod spellbook;
mod unit_menu;
mod world_trade;

use crate::lua_api::globals::channel_verbs::publish_chat_list_message;
use crate::lua_api::methods::{call_function_state, create_string, table_get};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
pub(crate) use world_trade::{register_blob_methods, register_stable_admin};

/// Global name and its Wrath reader.
type Functions = &'static [(&'static str, RustFn)];

/// Global name, `C_*` namespace and member. Use it only when arguments and returns are equal.
type Aliases = &'static [(&'static str, &'static str, &'static str)];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_group(lua, bindings::FUNCTIONS, bindings::ALIASES)?;
    register_group(lua, character::FUNCTIONS, character::ALIASES)?;
    register_group(lua, equipment_sets::FUNCTIONS, equipment_sets::ALIASES)?;
    register_group(
        lua,
        interface_options::FUNCTIONS,
        interface_options::ALIASES,
    )?;
    register_group(lua, macros::FUNCTIONS, macros::ALIASES)?;
    register_group(lua, reputation::FUNCTIONS, reputation::ALIASES)?;
    register_group(lua, spellbook::FUNCTIONS, spellbook::ALIASES)?;
    register_group(lua, world_trade::FUNCTIONS, world_trade::ALIASES)?;
    register_group(lua, social_quest::FUNCTIONS, social_quest::ALIASES)?;
    Ok(())
}

fn register_group(lua: &mut rilua::Lua, functions: Functions, aliases: Aliases) -> LuaResult<()> {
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

/// Prints the system line of a `GlobalStrings` format with one name.
fn system_line(state: &mut LuaState, key: &str, name: &str) -> LuaResult<()> {
    let globals = Val::Table(state.global);
    let format = table_get(state, globals, "format");
    let template = table_get(state, globals, key);
    let name = create_string(state, name);
    let message = call_function_state(state, format, &[template, name])?;
    publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")
}

/// Wrath predicates give 1 or nil, not a boolean.
fn flag(value: bool) -> Val {
    if value { Val::Num(1.0) } else { Val::Nil }
}

/// Wrath option panels pass "1" and "0". Lua takes "0" as true, the setters must not.
fn flag_argument(state: &LuaState, value: Val) -> bool {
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
