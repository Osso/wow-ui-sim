//! rilua RustFn equivalents of globals from utility_api, system_api, and spell_api.
//!
//! Each `pub fn` matches the `RustFn` signature:
//!   `fn(state: &mut LuaState) -> LuaResult<u32>`
//!
//! Arguments are extracted with `stack_val(state, n)` (1-based).
//! Return values are pushed with `state.push(val)` and counted in the return.

pub use sim_combat::lua_api::globals::utility_system_spell::assertsafe;
pub use sim_combat::lua_api::globals::utility_system_spell::bn_connected;
pub use sim_combat::lua_api::globals::utility_system_spell::bn_features_enabled;
pub use sim_combat::lua_api::globals::utility_system_spell::bn_features_enabled_and_connected;
pub use sim_combat::lua_api::globals::utility_system_spell::get_build_option;
pub use sim_combat::lua_api::globals::utility_system_spell::geterrorhandler;
pub use sim_combat::lua_api::globals::utility_system_spell::getglobal;
pub use sim_combat::lua_api::globals::utility_system_spell::is_beta_build;
pub use sim_combat::lua_api::globals::utility_system_spell::is_gm_client;
pub use sim_combat::lua_api::globals::utility_system_spell::is_public_build;
pub use sim_combat::lua_api::globals::utility_system_spell::is_public_test_client;
pub use sim_combat::lua_api::globals::utility_system_spell::nop;
pub use sim_combat::lua_api::globals::utility_system_spell::pcall;
pub(crate) use sim_combat::lua_api::globals::utility_system_spell::register_secure_environment_base_globals;
pub use sim_combat::lua_api::globals::utility_system_spell::register_static_constants;
pub(crate) use sim_combat::lua_api::globals::utility_system_spell::register_string_aliases;
use sim_combat::lua_api::globals::utility_system_spell::register_system_globals;
use sim_combat::lua_api::globals::utility_system_spell::register_utility_globals;
pub use sim_combat::lua_api::globals::utility_system_spell::securecall;
pub use sim_combat::lua_api::globals::utility_system_spell::securecallfunction;
pub use sim_combat::lua_api::globals::utility_system_spell::seterrorhandler;
pub use sim_combat::lua_api::globals::utility_system_spell::setglobal;
pub use sim_combat::lua_api::globals::utility_system_spell::strjoin;
pub use sim_combat::lua_api::globals::utility_system_spell::strsplit;
pub use sim_combat::lua_api::globals::utility_system_spell::strsplittable;
pub use sim_combat::lua_api::globals::utility_system_spell::t_contains;
pub use sim_combat::lua_api::globals::utility_system_spell::t_filter;
pub use sim_combat::lua_api::globals::utility_system_spell::t_index_of;
pub use sim_combat::lua_api::globals::utility_system_spell::tinsert;
pub use sim_combat::lua_api::globals::utility_system_spell::tremove;
pub use sim_combat::lua_api::globals::utility_system_spell::type_fn;
pub use sim_combat::lua_api::globals::utility_system_spell::wipe;
pub use sim_combat::lua_api::globals::utility_system_spell::xpcall;
mod c_addon_profiler;
mod c_addons;
mod spell_api;
#[cfg(not(feature = "client-wrath"))]
mod table_library;
mod table_util;

use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use spell_api::guid_unit_token;

pub use table_util::t_invert;
pub use table_util::table_util_find_indexed_mismatch;

// ── Registration ─────────────────────────────────────────────────────────────

/// Register all functions in this module as rilua globals.
///
/// Call this once after the rilua `Lua` instance is created.
pub fn register_all(lua: &mut rilua::Lua) -> rilua::LuaResult<()> {
    register_utility_globals(lua)?;
    register_system_globals(lua)?;
    spell_api::register_spell_globals(lua)?;
    crate::lua_api::globals::real::timerunning::register_all(lua)?;

    let state = lua.state_mut();
    register_system_tables(state)?;
    crate::c_api::register_utility_bootstrap_tables(state)?;
    c_addons::register_legacy_addon_globals(state)?;
    crate::lua_api::globals::real::container_legacy::register_legacy_container_globals(state)?;
    crate::lua_api::globals::real::item_legacy::register_legacy_item_globals(state)?;
    crate::lua_api::globals::real::spell_flyout_legacy::register_legacy_spell_flyout_globals(
        state,
    )?;
    crate::lua_api::globals::real::specialization_legacy::register_legacy_specialization_globals(
        state,
    )?;
    crate::lua_api::globals::real::loot_specialization::register(state)?;
    if crate::client_profile::ACTIVE.has_global_spell_intro() {
        crate::lua_api::globals::real::spell_intro::register(state)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    crate::lua_api::globals::real::set_role_button::register(state)?;
    #[cfg(feature = "cinematic-summary")]
    crate::lua_api::globals::real::cinematic_summary::register(state)?;
    crate::lua_api::globals::real::ui_widget_container::register_widget_container_mixin(state)?;

    Ok(())
}

fn register_system_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_library::register(state)?;
    table_util::register_table_util(state)?;
    c_addons::register_c_addons(state)?;
    c_addon_profiler::register_c_addon_profiler(state)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn type_global_returns_wow_type_names() {
        let env = WowLuaEnv::new().expect("fresh Lua env");
        let result: (String, String, String, String, String) = env
            .eval("return type('x'), type({}), type(function() end), type(1), type(nil)")
            .expect("type results");

        assert_eq!(
            result,
            (
                "string".to_string(),
                "table".to_string(),
                "function".to_string(),
                "number".to_string(),
                "nil".to_string(),
            )
        );
    }

    #[test]
    fn strjoin_concatenates_like_lua_concat() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                local joined = strjoin(",", "a", 1.5, "b")
                local ok_nil, err_nil = pcall(strjoin, ",", "a", nil)
                local ok_bool, err_bool = pcall(strjoin, ",", "a", true)
                return joined .. "|" .. strjoin(",") .. "|" .. strjoin(nil, "solo")
                    .. "|" .. tostring(ok_nil) .. ":" .. tostring(err_nil)
                    .. "|" .. tostring(ok_bool) .. ":" .. tostring(err_bool)
                "#,
            )
            .expect("strjoin probe should run");
        assert_eq!(
            result,
            "a,1.5,b||solo|false:attempt to concatenate a nil value\
             |false:attempt to concatenate a boolean value"
        );
    }
}
