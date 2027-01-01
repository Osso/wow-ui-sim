use rilua::LuaApiMut;
use sim_social::lua_api::globals::guild_probes::can_edit_guild_info;
use sim_social::lua_api::globals::guild_probes::can_edit_motd;
use sim_social::lua_api::globals::guild_probes::can_edit_public_note;
use sim_social::lua_api::globals::guild_probes::can_guild_demote;
use sim_social::lua_api::globals::guild_probes::can_guild_invite;
use sim_social::lua_api::globals::guild_probes::can_guild_promote;
use sim_social::lua_api::globals::guild_probes::can_guild_remove;
use sim_social::lua_api::globals::guild_probes::can_view_guild_recipes;
use sim_social::lua_api::globals::guild_probes::is_guild_leader;
use sim_social::lua_api::globals::guild_probes::query_guild_recipes;
#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_social::lua_api::globals::guild_probes::register_admin;
use sim_social::lua_api::globals::guild_probes::register_guild_event_queries;
use sim_social::lua_api::globals::guild_probes::register_guild_membership_queries;
use sim_social::lua_api::globals::guild_probes::register_guild_roster_queries;

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_guild_membership_queries(lua)?;
    register_guild_permission_queries(lua)?;
    register_guild_event_queries(lua)?;
    register_guild_roster_queries(lua)?;
    Ok(())
}

fn register_guild_permission_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CanGuildInvite", can_guild_invite)?;
    LuaApiMut::register_function(lua, "CanGuildRemove", can_guild_remove)?;
    LuaApiMut::register_function(lua, "CanEditPublicNote", can_edit_public_note)?;
    LuaApiMut::register_function(lua, "CanEditMOTD", can_edit_motd)?;
    // Retail Blizzard_Calendar.lua:2215 and 4181 and the Classic and Wrath
    // Blizzard_Calendar.lua consume this legacy global.
    LuaApiMut::register_function(
        lua,
        "CanEditGuildEvent",
        crate::c_api::c_calendar::can_edit_guild_event,
    )?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        super::real::wrath_guild_info::register_all(lua)?;
        super::real::wrath_guild_bank::register_all(lua)?;
    } else {
        LuaApiMut::register_function(lua, "CanEditGuildInfo", can_edit_guild_info)?;
        LuaApiMut::register_function(
            lua,
            "ViewGuildRecipes",
            super::missing_surface::professions::view_guild_recipes,
        )?;
    }
    LuaApiMut::register_function(lua, "CanGuildPromote", can_guild_promote)?;
    LuaApiMut::register_function(lua, "CanGuildDemote", can_guild_demote)?;
    LuaApiMut::register_function(lua, "IsGuildLeader", is_guild_leader)?;
    LuaApiMut::register_function(lua, "QueryGuildRecipes", query_guild_recipes)?;
    LuaApiMut::register_function(lua, "CanViewGuildRecipes", can_view_guild_recipes)?;
    Ok(())
}
