//! Wrath-only modeled legacy adapters; source-grounded positions, explicit inputs.
use sim_system::lua_api::globals::real::wrath_legacy::close_battlefield;
use sim_system::lua_api::globals::real::wrath_legacy::get_battlefield_info;
use sim_system::lua_api::globals::real::wrath_legacy::get_current_map_continent;
use sim_system::lua_api::globals::real::wrath_legacy::get_current_map_zone;
use sim_system::lua_api::globals::real::wrath_legacy::get_holiday_battleground_bonus;
use sim_system::lua_api::globals::real::wrath_legacy::get_map_landmark_info;
use sim_system::lua_api::globals::real::wrath_legacy::get_num_map_landmarks;
use sim_system::lua_api::globals::real::wrath_legacy::get_random_battleground_bonus;
pub(crate) use sim_system::lua_api::globals::real::wrath_legacy::register_admin;
use sim_system::lua_api::globals::real::wrath_legacy::request_battleground_info;
use sim_system::lua_api::globals::real::wrath_legacy::set_who_to_ui;
mod action_bar;
pub(super) mod companions;
use rilua::LuaApiMut;

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    action_bar::register(lua)?;
    // Minimap_SetPing needs the native global alias, not a missing-function placeholder.
    // 12340 FrameScript compat text publishes random, not randomseed.
    lua.exec("sqrt = math.sqrt; random = math.random")?;
    super::legacy_skills::register_all(lua)?;
    LuaApiMut::register_function(lua, "GetCurrentMapContinent", get_current_map_continent)?;
    LuaApiMut::register_function(lua, "GetCurrentMapZone", get_current_map_zone)?;
    LuaApiMut::register_function(lua, "GetNumMapLandmarks", get_num_map_landmarks)?;
    LuaApiMut::register_function(lua, "GetMapLandmarkInfo", get_map_landmark_info)?;
    LuaApiMut::register_function(
        lua,
        "RequestBattlegroundInstanceInfo",
        request_battleground_info,
    )?;
    LuaApiMut::register_function(lua, "GetBattlefieldInfo", get_battlefield_info)?;
    LuaApiMut::register_function(lua, "CloseBattlefield", close_battlefield)?;
    LuaApiMut::register_function(
        lua,
        "GetRandomBGHonorCurrencyBonuses",
        get_random_battleground_bonus,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetHolidayBGHonorCurrencyBonuses",
        get_holiday_battleground_bonus,
    )?;
    companions::register(lua)?;
    LuaApiMut::register_function(lua, "SetWhoToUI", set_who_to_ui)?;
    LuaApiMut::register_function(lua, "SendWho", crate::c_api::who_routing::send_who)?;
    Ok(())
}
