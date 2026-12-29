//! `Enum` and `Constants` as the API documentation of the client gives them (Retail, PTR,
//! Forever). `tools/gen_documented_globals.py` writes the tables.

use super::{ensure_global_table, ensure_table_field};
use crate::lua_api::methods::{table_get, val_to_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_data_profile::Constant;
use sim_data_profile::documented_globals::{CLIENT_ENUMS, CONSTANTS, SHARED_ENUMS};

/// The undocumented members of the documented enums. When the cleanup restore starts they are
/// members of client Lua (`CooldownViewerCategory.HiddenActive`).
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
/// Some of those tables write only the ordinary enum, so the secure one (Retail) is read too.
fn set_changed_members(
    state: &mut LuaState,
    table: Val,
    documented: &[(&str, i64)],
) -> LuaResult<()> {
    let Val::Table(ordinary) = table else {
        unreachable!("an Enum member must be a table");
    };
    let secure = crate::lua_bridge::namespace_peer(state, ordinary)?.map(Val::Table);
    for &(member, value) in documented {
        let value = Val::Num(value as f64);
        let mut differs = |table| table_get(state, table, member) != value;
        if differs(table) || secure.is_some_and(differs) {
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
        .filter(|(_, value)| !value.is_nil()) // the table keeps the key of a removed member
        .filter_map(|(key, _)| val_to_string(state, *key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    /// The differences between the documented enums and the `Enum` table of one environment.
    fn differences(state: &mut LuaState, enums: Val) -> Vec<String> {
        let mut found = Vec::new();
        for &(name, members) in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
            let table = table_get(state, enums, name);
            let others = other_members(state, table, members);
            found.extend(others.iter().map(|member| format!("extra {name}.{member}")));
            for &(member, value) in members {
                if table_get(state, table, member) != Val::Num(value as f64) {
                    found.push(format!("{name}.{member} is not {value}"));
                }
            }
        }
        found
    }

    fn assert_only_documented_members(env: &WowLuaEnv, step: &str) {
        for path in [
            "return Enum",
            "return __secureenv and __secureenv.Enum or Enum",
        ] {
            let mut lua = env.rilua_mut();
            let enums = lua
                .load(path)
                .and_then(|chunk| lua.call_function(&chunk, &[]));
            let enums = enums.expect("Enum")[0];
            assert_eq!(
                differences(lua.state_mut(), enums),
                [""; 0],
                "{step}: {path}"
            );
        }
    }

    #[test]
    fn every_documented_enum_has_only_documented_members() {
        let env = WowLuaEnv::new().unwrap();
        assert_only_documented_members(&env, "start");
        env.restore_post_cleanup_globals();
        #[cfg(feature = "retail-12-1-0")]
        crate::ptr::compat_bootstrap::apply_post_load(&env);
        assert_only_documented_members(&env, "cleanup restore");
    }
}
