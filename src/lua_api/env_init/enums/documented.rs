//! `Enum` and `Constants` as the API documentation of the client gives them (Retail, PTR,
//! Forever). `tools/gen_documented_globals.py` writes the tables.

use super::{ensure_global_table, ensure_table_field, generated::set_members};
use crate::lua_api::methods::{table_get, val_to_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::Constant;
use sim_data_profile::documented_globals::{CLIENT_ENUMS, CONSTANTS, SHARED_ENUMS};

/// 64-bit flag enums: the members and the `Meta` values are hexadecimal text.
const TEXT_FLAG_ENUMS: [&str; 2] = ["AccountStateLoadedFlags", "CreateAllAccountData"];

/// A documented enum gets exactly its documented members. Enums without documentation stay.
pub(super) fn publish_enums(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let enums = ensure_global_table(state, "Enum");
    for &table in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
        remove_members(state, enums, table.0)?;
        set_members(state, enums, table, |_, value| Val::Num(value as f64))?;
    }
    if !CLIENT_ENUMS.is_empty() {
        for name in TEXT_FLAG_ENUMS {
            publish_text_meta(state, enums, name)?;
        }
    }
    Ok(())
}

fn publish_text_meta(state: &mut LuaState, enums: Val, name: &str) -> LuaResult<()> {
    let table = ensure_table_field(state, enums, name);
    let mut flags = Vec::new();
    for member in member_names(state, table) {
        let flag = table_get(state, table, &member);
        flags.extend(val_to_string(state, flag));
    }
    let count = format!("0x{:016x}", flags.len());
    let (Some(min), Some(max)) = (flags.iter().min(), flags.iter().max()) else {
        return Ok(());
    };
    let meta = ensure_table_field(state, enums, &format!("{name}Meta"));
    for (member, text) in [("MinValue", min), ("MaxValue", max), ("NumValues", &count)] {
        let text = Val::Str(state.gc.intern_string(text.as_bytes()));
        crate::c_api::set_namespace_member(state, meta, member, text)?;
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

fn remove_members(state: &mut LuaState, enums: Val, name: &str) -> LuaResult<()> {
    let table = ensure_table_field(state, enums, name);
    for member in member_names(state, table) {
        crate::c_api::set_namespace_member(state, table, &member, Val::Nil)?;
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
