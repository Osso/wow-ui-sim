//! `GetBuildInfo` for every client profile, from `client_profile`.

use crate::client_profile::{
    ACTIVE, CLIENT_BUILD_DATE, CLIENT_INTERFACE, ClientProfile, client_identity,
};
use crate::lua_api::globals::strings::build_info_string;
use crate::lua_api::methods::{borrow_state, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetBuildInfo", get_build_info)?;
    Ok(())
}

/// Returns by client: Wrath 3.3.5a 4 (INFERRED from 3.x addon use), Classic 7
/// and Retail family 6 (wowless `GetBuildInfo` outputs).
/// Returns 5 and 6: see `push_extra_returns`.
fn get_build_info(state: &mut LuaState) -> LuaResult<u32> {
    let (version, build) =
        client_identity().map_err(|error| rilua::runtime_error(error.to_string()))?;
    let version = create_string(state, &version);
    let build = create_string(state, &build);
    let date = create_string(state, CLIENT_BUILD_DATE);
    state.push(version);
    state.push(build);
    state.push(date);
    state.push(Val::Num(f64::from(CLIENT_INTERFACE)));
    if ACTIVE == ClientProfile::Wrath {
        return Ok(4);
    }
    Ok(4 + push_extra_returns(state)?)
}

/// Localized version and build type, then the interface again on Classic.
/// VERIFIED (clean-room request 147): `VERSION`, then `RELEASE_BUILD`, one space
/// and `X64_BUILD`. INFERRED: a string outside the screen's flags is empty.
fn push_extra_returns(state: &mut LuaState) -> LuaResult<u32> {
    let screen_kind = borrow_state(state)?.screen_kind;
    let text = |name| build_info_string(name, screen_kind);
    let build_type = format!("{} {}", text("RELEASE_BUILD"), text("X64_BUILD"));
    let version = create_string(state, text("VERSION"));
    let build_type = create_string(state, &build_type);
    state.push(version);
    state.push(build_type);
    if ACTIVE.shares_retail_12_api() {
        return Ok(2);
    }
    state.push(Val::Num(f64::from(CLIENT_INTERFACE)));
    Ok(3)
}

#[cfg(test)]
mod tests {
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// Exact returns of each client in the world. Era `RELEASE_BUILD` has the
    /// Game flag (wowless `GetBuildInfo_1_15_0`).
    fn expected() -> &'static str {
        match ACTIVE {
            ClientProfile::Retail => "12.1.5|70783|Jun 17 2026|120105|| ",
            ClientProfile::Ptr => "12.1.7|70493|Jun 17 2026|120107|| ",
            ClientProfile::WowForever => "1.60.1|70707|Jun 17 2026|16001|| ",
            ClientProfile::Wrath => "3.3.5|12340|Jun 24 2010|30300",
            ClientProfile::Mists => "5.5.4|70268|Jun 17 2026|50504|| |50504",
            ClientProfile::Era | ClientProfile::Anniversary => {
                "1.15.9|70003|Jun 17 2026|11509||Release |11509"
            }
        }
    }

    #[test]
    fn get_build_info_returns_this_clients_identity() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let returns: String = env
            .eval(
                r##"local out = {}
                for index = 1, select("#", GetBuildInfo()) do
                    out[index] = tostring((select(index, GetBuildInfo())))
                end
                return table.concat(out, "|")"##,
            )
            .unwrap();
        assert_eq!(returns, expected());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn login_screen_returns_the_glue_build_strings() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.set_screen_mode(crate::screen::ScreenKind::Login);
        let strings: String = env
            .eval("return string.format('%s|%s', select(5, GetBuildInfo()))")
            .unwrap();
        assert_eq!(strings, "Version|Release x64");
    }

    /// `LE_EXPANSION_LEVEL_CURRENT`, `GetExpansionLevel`,
    /// `GetClassicExpansionLevel`, then AtLeast(4) and AtMost(2).
    fn expected_expansion() -> &'static str {
        match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => "11 11 10 true false",
            ClientProfile::WowForever => "0 0 0 false true",
            ClientProfile::Wrath => "2 2 2 false true",
            ClientProfile::Mists => "4 4 4 true false",
            ClientProfile::Era | ClientProfile::Anniversary => "0 0 0 false true",
        }
    }

    #[test]
    fn expansion_queries_return_this_clients_expansion() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let values: String = env
            .eval(
                "return string.format('%d %d %d %s %s', LE_EXPANSION_LEVEL_CURRENT, \
                 GetExpansionLevel(), GetClassicExpansionLevel(), \
                 tostring(ClassicExpansionAtLeast(4)), tostring(ClassicExpansionAtMost(2)))",
            )
            .unwrap();
        assert_eq!(values, expected_expansion());
    }

    /// `ReputationFrame.lua` offers "Show Legacy Reputations" only if both are equal.
    #[test]
    fn the_player_owns_the_expansion_of_the_server() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let levels: (i32, i32) = env
            .eval("return GetExpansionLevel(), GetServerExpansionLevel()")
            .unwrap();
        assert_eq!(levels.0, levels.1);
    }

    #[test]
    fn only_the_ptr_is_a_test_build() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let test_build: bool = env.eval("return IsTestBuild()").unwrap();
        assert_eq!(test_build, ACTIVE == ClientProfile::Ptr);
    }

    /// Every client has the degree-based math globals: Wrath natively, the
    /// others through Blizzard_SharedXMLBase/Compat.lua after it loads.
    #[cfg(feature = "client-wrath")]
    #[test]
    fn wrath_math_globals_use_degrees() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let values: String = env
            .eval(
                "return string.format('%.3f %.3f %.3f %.0f %.0f %.0f %.0f', \
                 sin(30), cos(60), tan(45), asin(1), acos(0), atan(1), atan2(1, 0))",
            )
            .unwrap();
        assert_eq!(values, "0.500 0.500 1.000 90 90 45 90");
    }

    /// Forever `SecureHelper.lua:91` calls it from secure code.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn issecurevalue_is_true_for_secure_callers() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let secure: bool = env.eval("return (issecurevalue(print))").unwrap();
        assert!(secure);
    }
}
