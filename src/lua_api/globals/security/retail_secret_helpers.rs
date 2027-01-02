use rilua::LuaApiMut;
use rilua::LuaResult;
use sim_combat::lua_api::globals::security::retail_secret_helpers::canaccesssecrets;
use sim_combat::lua_api::globals::security::retail_secret_helpers::dropsecretaccess;
use sim_combat::lua_api::globals::security::retail_secret_helpers::hasanysecretvalues;
use sim_combat::lua_api::globals::security::retail_secret_helpers::issecrettable;

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_secret_helper(lua, "canaccesssecrets", canaccesssecrets)?;
    register_secret_helper(lua, "hasanysecretvalues", hasanysecretvalues)?;
    register_secret_helper(lua, "dropsecretaccess", dropsecretaccess)?;
    register_secret_helper(lua, "issecrettable", issecrettable)
}

fn register_secret_helper(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_global_function_if_missing_from_r88y(lua, name, function)
    } else {
        LuaApiMut::register_function(lua, name, function)
    }
}
