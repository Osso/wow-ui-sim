//! `Enum` as the API documentation of the client gives it and `Constants` as the capture of
//! the client gives it (Retail, PTR, Forever). `tools/gen_documented_globals.py` writes the
//! tables.

use super::{ensure_global_table, ensure_table_field};
use crate::lua_api::methods::{table_get, val_to_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_data_profile::Constant;
use sim_data_profile::documented_globals::{CLIENT_ENUMS, CONSTANTS, SHARED_ENUMS};

/// 64-bit flag enums: the members and the `Meta` values are hexadecimal text.
const TEXT_FLAG_ENUMS: [&str; 2] = ["AccountStateLoadedFlags", "CreateAllAccountData"];

/// 64-bit ID enums: the documentation has numbers, the client has hexadecimal text
/// (VERIFIED wowless `wowt` and `wowf`), also in `Meta`.
const TEXT_ID_ENUMS: [&str; 6] = [
    "DiscordChannelID",
    "DiscordGuildID",
    "DiscordID",
    "DiscordLobbyID",
    "DiscordMemberID",
    "DiscordMessageID",
];

/// A documented enum gets exactly its documented members.
/// Enums without documentation stay.
pub(super) fn publish_enums(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let enums = ensure_global_table(state, "Enum");
    for &(name, members) in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
        let table = ensure_table_field(state, enums, name);
        for member in other_members(state, table, members) {
            crate::c_api::set_namespace_member(state, table, &member, Val::Nil)?;
        }
        set_changed_members(state, name, table, members)?;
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
    let count = hexadecimal_text(flags.len() as i64);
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

fn hexadecimal_text(value: i64) -> String {
    format!("0x{value:016x}")
}

fn documented_value(state: &mut LuaState, name: &str, value: i64) -> Val {
    if TEXT_ID_ENUMS.contains(&name.trim_end_matches("Meta")) {
        let text = hexadecimal_text(value);
        return Val::Str(state.gc.intern_string(text.as_bytes()));
    }
    Val::Num(value as f64)
}

/// Whether the client has generated constants. The others take the hand list.
pub(super) fn has_constants() -> bool {
    !CONSTANTS.is_empty()
}

/// `Constants` has exactly the tables and members of the capture of the client.
pub(super) fn publish_constants(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let constants = ensure_global_table(state, "Constants");
    for &(name, members) in CONSTANTS {
        let table = ensure_table_field(state, constants, name);
        for &(member, value) in members {
            let value = constant_value(state, value);
            crate::c_api::set_namespace_member(state, table, member, value)?;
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
    name: &str,
    table: Val,
    documented: &[(&str, i64)],
) -> LuaResult<()> {
    let Val::Table(ordinary) = table else {
        unreachable!("an Enum member must be a table");
    };
    let secure = crate::lua_bridge::namespace_peer(state, ordinary)?.map(Val::Table);
    for &(member, value) in documented {
        let value = documented_value(state, name, value);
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
    use super::super::screens::is_on_screen;
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;

    /// The differences between the documented enums and the `Enum` table of one environment.
    fn differences(state: &mut LuaState, enums: Val, screen: ScreenKind) -> Vec<String> {
        let mut found = Vec::new();
        for &(name, members) in SHARED_ENUMS.iter().chain(CLIENT_ENUMS) {
            let table = table_get(state, enums, name);
            if !is_on_screen(name, screen) {
                if table != Val::Nil {
                    found.push(format!("{name} is of another screen"));
                }
                continue;
            }
            let others = other_members(state, table, members);
            found.extend(others.iter().map(|member| format!("extra {name}.{member}")));
            for &(member, value) in members {
                let expected = documented_value(state, name, value);
                if table_get(state, table, member) != expected {
                    found.push(format!("{name}.{member} is not {value}"));
                }
            }
        }
        found
    }

    fn has_value(state: &LuaState, actual: Val, expected: Constant) -> bool {
        match expected {
            Constant::Num(number) => actual == Val::Num(number),
            Constant::Bool(flag) => actual == Val::Bool(flag),
            Constant::Str(text) => {
                matches!(actual, Val::Str(_))
                    && val_to_string(state, actual).as_deref() == Some(text)
            }
        }
    }

    /// The differences between the captured constants and the `Constants` table of one
    /// environment, in both directions.
    fn constant_differences(state: &mut LuaState, constants: Val) -> Vec<String> {
        let mut tables = member_names(state, constants);
        tables.retain(|table| !CONSTANTS.iter().any(|(name, _)| name == table));
        let mut found: Vec<_> = tables.iter().map(|name| format!("extra {name}")).collect();
        for &(name, members) in CONSTANTS {
            let table = table_get(state, constants, name);
            if !matches!(table, Val::Table(_)) {
                found.push(format!("missing {name}"));
                continue;
            }
            let mut others = member_names(state, table);
            others.retain(|other| !members.iter().any(|(member, _)| member == other));
            found.extend(others.iter().map(|member| format!("extra {name}.{member}")));
            for &(member, value) in members {
                let actual = table_get(state, table, member);
                if !has_value(state, actual, value) {
                    found.push(format!("{name}.{member} is not {value:?}"));
                }
            }
        }
        found
    }

    #[test]
    fn the_constants_are_exactly_those_of_the_capture() {
        if !has_constants() {
            return;
        }
        let env = WowLuaEnv::new().unwrap();
        for path in ["return Constants", "return __secureenv.Constants"] {
            let mut lua = env.rilua_mut();
            let constants = lua
                .load(path)
                .and_then(|chunk| lua.call_function(&chunk, &[]));
            let constants = constants.expect("Constants")[0];
            assert_eq!(
                constant_differences(lua.state_mut(), constants),
                [""; 0],
                "{path}"
            );
        }
    }

    fn assert_only_documented_members(env: &WowLuaEnv, step: &str) {
        let screen = env.state().borrow().screen_kind;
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
                differences(lua.state_mut(), enums, screen),
                [""; 0],
                "{step}: {path}"
            );
        }
    }

    #[test]
    fn every_documented_enum_has_only_documented_members() {
        let env = WowLuaEnv::new().unwrap();
        assert_only_documented_members(&env, "start");
        #[cfg(feature = "retail-12-1-0")]
        {
            crate::ptr::compat_bootstrap::apply_post_load(&env);
            assert_only_documented_members(&env, "post load");
        }
        env.set_screen_mode(ScreenKind::Login);
        assert_only_documented_members(&env, "login");
    }
}
