//! `Enum` and `Constants` as the API documentation of the client gives them (Retail, PTR,
//! Forever). `tools/gen_documented_globals.py` writes the tables.

use super::{ensure_global_table, ensure_table_field};
use crate::lua_api::methods::{table_get, val_to_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_data_profile::Constant;
use sim_data_profile::documented_globals::{CLIENT_ENUMS, CONSTANTS, SHARED_ENUMS};

/// The undocumented members of the documented enums. Before the simulator writes its tables
/// they are members of client Lua (`CooldownViewerCategory.HiddenActive`): none at the first
/// call, and the add-ons have added theirs when the cleanup restore calls again.
pub(super) fn client_members(lua: &mut rilua::Lua) -> Vec<(&'static str, String)> {
    let state = lua.state_mut();
    let enums = ensure_global_table(state, "Enum");
    let mut found = Vec::new();
    for &(name, members) in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
        let table = table_get(state, enums, name);
        if !table.is_nil() {
            let others = other_members(state, table, members);
            found.extend(others.into_iter().map(|member| (name, member)));
        }
    }
    found
}

/// A documented enum gets exactly its documented members and keeps those of client Lua.
/// Enums without documentation stay.
pub(super) fn publish_enums(
    lua: &mut rilua::Lua,
    client_members: &[(&str, String)],
) -> crate::Result<()> {
    let state = lua.state_mut();
    let enums = ensure_global_table(state, "Enum");
    for &(name, members) in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
        let table = ensure_table_field(state, enums, name);
        for member in other_members(state, table, members) {
            if !client_members.contains(&(name, member.clone())) {
                crate::c_api::set_namespace_member(state, table, &member, Val::Nil)?;
            }
        }
        set_changed_members(state, table, members)?;
    }
    Ok(())
}

/// Add the documented constants that no other source gives. A constant that is already there
/// stays: the documentation writes some signed values unsigned
/// (`CombatLogObjectMasks.COMBATLOG_OBJECT_SPECIAL_MASK` is -65536 in the client).
pub(super) fn publish_missing_constants(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let constants = ensure_global_table(state, "Constants");
    for &(name, members) in CONSTANTS {
        let current = table_get(state, constants, name);
        for &(member, value) in members {
            if table_get(state, current, member).is_nil() {
                let table = ensure_table_field(state, constants, name);
                let value = constant_value(state, value);
                crate::c_api::set_namespace_member(state, table, member, value)?;
            }
        }
    }
    Ok(())
}

fn constant_value(state: &mut LuaState, value: Constant) -> Val {
    match value {
        Constant::Num(number) => Val::Num(number),
        Constant::Bool(flag) => Val::Bool(flag),
        Constant::Str(text) => Val::Str(state.gc.intern_string(text.as_bytes())),
    }
}

fn other_members(state: &LuaState, table: Val, documented: &[(&str, i64)]) -> Vec<String> {
    let mut names = member_names(state, table);
    names.retain(|member| !documented.iter().any(|(name, _)| name == member));
    names
}

/// Most members have their value from the other tables already, and a write costs more than a read.
fn set_changed_members(
    state: &mut LuaState,
    table: Val,
    documented: &[(&str, i64)],
) -> LuaResult<()> {
    for &(member, value) in documented {
        let value = Val::Num(value as f64);
        if table_get(state, table, member) != value {
            crate::c_api::set_namespace_member(state, table, member, value)?;
        }
    }
    Ok(())
}

fn member_names(state: &LuaState, table: Val) -> Vec<String> {
    let Val::Table(table) = table else {
        unreachable!("an Enum member must be a table");
    };
    let entries = state.gc.tables.get(table).map(|table| table.hash_entries());
    entries
        .unwrap_or_default()
        .iter()
        .filter_map(|(key, _)| val_to_string(state, *key))
        .collect()
}
