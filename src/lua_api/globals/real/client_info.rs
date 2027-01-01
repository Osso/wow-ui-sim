use rilua::LuaApiMut;
use sim_system::lua_api::globals::real::client_info::get_account_expansion_level;
use sim_system::lua_api::globals::real::client_info::get_expansion_level;
#[cfg(feature = "client-ptr")]
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::real::client_info::get_game_family;
#[cfg(feature = "client-ptr")]
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::real::client_info::get_game_type;
use sim_system::lua_api::globals::real::client_info::get_locale;
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::real::client_info::is_demon_hunter_available;
use sim_system::lua_api::globals::real::client_info::is_mac_client;
use sim_system::lua_api::globals::real::client_info::is_windows_client;
#[cfg(modern_retail_api)]
pub(crate) use sim_system::lua_api::globals::real::client_info::register_admin;
#[cfg(not(feature = "client-wrath"))]
use sim_system::lua_api::globals::real::client_info::register_later_queries;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    // The 3.3.5 stock files call these too.
    LuaApiMut::register_function(lua, "GetExpansionLevel", get_expansion_level)?;
    LuaApiMut::register_function(lua, "GetAccountExpansionLevel", get_account_expansion_level)?;
    LuaApiMut::register_function(lua, "GetLocale", get_locale)?;
    LuaApiMut::register_function(lua, "IsMacClient", is_mac_client)?;
    LuaApiMut::register_function(lua, "IsWindowsClient", is_windows_client)?;
    #[cfg(not(feature = "client-wrath"))]
    register_later_queries(lua)?;
    super::global_observations::register_all(lua)?;
    #[cfg(modern_retail_api)]
    register_modern_queries(lua)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_modern_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-ptr")]
    {
        LuaApiMut::register_function(lua, "GetGameFamily", get_game_family)?;
        LuaApiMut::register_function(lua, "GetGameType", get_game_type)?;
    }
    LuaApiMut::register_function(
        lua,
        "IsCharacterTimerunning",
        super::glue_character_season::is_character_timerunning,
    )?;
    LuaApiMut::register_function(lua, "IsDemonHunterAvailable", is_demon_hunter_available)?;
    super::unit_observations::register_all(lua)?;
    Ok(())
}
