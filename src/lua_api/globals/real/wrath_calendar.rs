//! Native 12340 Calendar event labels, guild invite defaults and month views.
//!
//! The month, selection and day-record views read the `C_Calendar` model and
//! return the value lists that Wrath `Blizzard_Calendar.lua` unpacks.
use crate::c_api::c_calendar;
use rilua::LuaApiMut;
use rilua::LuaResult;
use sim_social::lua_api::globals::real::wrath_calendar::can_send_invite;
use sim_social::lua_api::globals::real::wrath_calendar::default_guild_filter;
use sim_social::lua_api::globals::real::wrath_calendar::event_types;
use sim_social::lua_api::globals::real::wrath_calendar::register_views;
use sim_social::lua_api::globals::real::wrath_calendar::repeat_options;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CalendarEventGetTypes", event_types)?;
    LuaApiMut::register_function(lua, "CalendarEventGetRepeatOptions", repeat_options)?;
    LuaApiMut::register_function(lua, "CalendarCanSendInvite", can_send_invite)?;
    LuaApiMut::register_function(lua, "CalendarDefaultGuildFilter", default_guild_filter)?;
    register_views(lua)?;
    c_calendar::register_wrath_editor(lua)
}
