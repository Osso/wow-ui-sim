use rilua::LuaApiMut;
use sim_system::lua_api::globals::real::wrath_startup_queries::get_bag_name;
use sim_system::lua_api::globals::real::wrath_startup_queries::get_num_friends;
use sim_system::lua_api::globals::real::wrath_startup_queries::get_party_leader_index;
use sim_system::lua_api::globals::real::wrath_startup_queries::get_party_member;
use sim_system::lua_api::globals::real::wrath_startup_queries::get_trainer_filter;
use sim_system::lua_api::globals::real::wrath_startup_queries::is_party_leader;
use sim_system::lua_api::globals::real::wrath_startup_queries::is_raid_leader;
use sim_system::lua_api::globals::real::wrath_startup_queries::offhand_has_weapon;
use sim_system::lua_api::globals::real::wrath_startup_queries::set_trainer_filter;
use sim_system::lua_api::globals::real::wrath_startup_queries::unit_is_party_leader;
use sim_system::lua_api::globals::real::wrath_startup_queries::unit_is_tapped;
use sim_system::lua_api::globals::real::wrath_startup_queries::unit_is_tapped_by_all_threat_list;
use sim_system::lua_api::globals::real::wrath_startup_queries::unit_is_tapped_by_player;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumFriends", get_num_friends)?;
    super::wrath_friends::register_all(lua)?;
    super::wrath_autocomplete::register_all(lua)?;
    super::tracked_achievements::register_all(lua)?;
    LuaApiMut::register_function(lua, "OffhandHasWeapon", offhand_has_weapon)?;
    LuaApiMut::register_function(lua, "GetTrainerServiceTypeFilter", get_trainer_filter)?;
    LuaApiMut::register_function(lua, "SetTrainerServiceTypeFilter", set_trainer_filter)?;
    LuaApiMut::register_function(lua, "IsRaidLeader", is_raid_leader)?;
    // The Wrath consumer combines this with IsRaidLeader. Do not read the
    // unrelated WoWLabs matchmaking party used by the earlier registration.
    LuaApiMut::register_function(lua, "IsPartyLeader", is_party_leader)?;
    LuaApiMut::register_function(lua, "UnitIsPartyLeader", unit_is_party_leader)?;
    LuaApiMut::register_function(lua, "UnitIsTapped", unit_is_tapped)?;
    LuaApiMut::register_function(lua, "UnitIsTappedByPlayer", unit_is_tapped_by_player)?;
    LuaApiMut::register_function(
        lua,
        "UnitIsTappedByAllThreatList",
        unit_is_tapped_by_all_threat_list,
    )?;
    LuaApiMut::register_function(lua, "GetPartyMember", get_party_member)?;
    LuaApiMut::register_function(lua, "GetPartyLeaderIndex", get_party_leader_index)?;
    LuaApiMut::register_function(lua, "GetBagName", get_bag_name)?;
    LuaApiMut::register_function(
        lua,
        "SetBagPortraitTexture",
        crate::c_api::container_item_queries::bag_portrait,
    )?;
    super::legacy_gamma::register_all(lua)?;
    super::wrath_voice::register_all(lua)?;
    crate::lua_api::workarounds::wrath_startup_defaults::register_all(lua)?;
    Ok(())
}
