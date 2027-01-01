#[cfg(test)]
use crate::lua_api::methods::table_get;
#[cfg(test)]
use crate::lua_api::methods::val_to_string;
#[cfg(test)]
use rilua::LuaApiMut;
#[cfg(test)]
use rilua::Val;
#[cfg(test)]
use rilua::vm::state::LuaState;
#[cfg(test)]
use sim_data_profile::Constant;
#[cfg(test)]
use sim_data_profile::documented_globals::CLIENT_ENUMS;
#[cfg(test)]
use sim_data_profile::documented_globals::CONSTANTS;
#[cfg(test)]
use sim_data_profile::documented_globals::SHARED_ENUMS;
#[cfg(test)]
use sim_system::lua_api::env_init::enums::documented::documented_value;
#[cfg(test)]
pub(super) use sim_system::lua_api::env_init::enums::documented::has_constants;
#[cfg(test)]
use sim_system::lua_api::env_init::enums::documented::member_names;
#[cfg(test)]
use sim_system::lua_api::env_init::enums::documented::other_members;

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
        env.set_screen_mode(ScreenKind::Login);
        assert_only_documented_members(&env, "login");
    }
}
