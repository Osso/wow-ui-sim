use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaApiMut;
use rilua::LuaResult;
use sim_system::lua_api::globals::real::table_extensions::contains;
use sim_system::lua_api::globals::real::table_extensions::count;
use sim_system::lua_api::globals::real::table_extensions::index_of;
use sim_system::lua_api::globals::real::table_extensions::is_empty;
use sim_system::lua_api::globals::real::table_extensions::keys;
use sim_system::lua_api::globals::real::table_extensions::register_secure_count;
#[cfg(modern_retail_api)]
pub(crate) use sim_system::lua_api::globals::real::table_extensions::register_wipe;
use sim_system::lua_api::globals::real::table_extensions::remove_unordered;
use sim_system::lua_api::globals::real::table_extensions::remove_value;
pub(super) use sim_system::lua_api::globals::real::table_extensions::table_library;
use sim_system::lua_api::globals::real::table_extensions::values;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let table = table_library(state)?;
    table_set_rust_fn_static(state, table, "indexof", index_of)?;
    table_set_rust_fn_static(state, table, "contains", contains)?;
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_namespace_function_from_r88y(state, "table", "count", count)?;
        register_secure_count(state)?;
    } else {
        table_set_rust_fn_static(state, table, "count", count)?;
    }
    table_set_rust_fn_static(state, table, "isempty", is_empty)?;
    table_set_rust_fn_static(state, table, "removeunordered", remove_unordered)?;
    table_set_rust_fn_static(state, table, "removevalue", remove_value)?;
    table_set_rust_fn_static(state, table, "keys", keys)?;
    table_set_rust_fn_static(state, table, "values", values)?;
    Ok(())
}

#[cfg(all(test, modern_retail_api))]
mod usage_tests;

/// The R88y publication flags are Retail measurements; PTR publishes ordinary functions only.
#[cfg(all(test, feature = "client-retail", feature = "retail-12-1-5"))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn retail_table_count_has_distinct_handlers_in_separate_library_tables() {
        let env = WowLuaEnv::new().expect("lua env");
        let result: (bool, bool, bool, bool, bool) = env
            .eval(
                r#"
                local ordinary = rawget(table, "count")
                local secureTable = rawget(__secureenv, "table")
                local secure = type(secureTable) == "table" and rawget(secureTable, "count")
                return type(ordinary) == "function",
                    type(secure) == "function",
                    type(secureTable) == "table" and not rawequal(table, secureTable)
                        and not rawequal(ordinary, secure),
                    type(rawget(table, "keys")) == "function"
                        and type(rawget(secureTable, "keys")) == "function",
                    rawget(table, "join") == nil and rawget(secureTable, "join") == nil
                "#,
            )
            .expect("table.count copies should remain distinct");
        assert_eq!(result, (true, true, true, true, true));
    }
}
