use rilua::LuaApiMut;
use rilua::LuaResult;
pub(crate) use sim_base::lua_api::globals::channel_verbs::publish_system_line;
use sim_social::lua_api::globals::channel_verbs::channel_ban;
use sim_social::lua_api::globals::channel_verbs::channel_invite;
use sim_social::lua_api::globals::channel_verbs::channel_kick;
use sim_social::lua_api::globals::channel_verbs::channel_leave;
use sim_social::lua_api::globals::channel_verbs::channel_moderator;
use sim_social::lua_api::globals::channel_verbs::channel_unmoderator;
use sim_social::lua_api::globals::channel_verbs::enumerate_server_channels;
use sim_social::lua_api::globals::channel_verbs::get_channel_list;
use sim_social::lua_api::globals::channel_verbs::get_channel_name;
use sim_social::lua_api::globals::channel_verbs::join_channel_by_name;
pub(crate) use sim_social::lua_api::globals::channel_verbs::join_permanent_channel;
use sim_social::lua_api::globals::channel_verbs::join_temporary_channel;
use sim_social::lua_api::globals::channel_verbs::list_channel_by_name;
use sim_social::lua_api::globals::channel_verbs::list_channels;
use sim_social::lua_api::globals::channel_verbs::register_chat_info_namespace;
use sim_social::lua_api::globals::channel_verbs::set_chat_channel_group;
use sim_social::lua_api::globals::channel_verbs::swap_chat_channel_links;

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder.set_function("SetChatChannelGroup", set_chat_channel_group)?;
    let builder = super::real::channel_invites::register_admin(builder)?;
    super::real::display_channels::register_admin(builder)
}

fn register_display_channel_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use super::real::display_channels as display;
    LuaApiMut::register_function(
        lua,
        "GetNumDisplayChannels",
        display::get_num_display_channels,
    )?;
    LuaApiMut::register_function(lua, "GetNumGroupChannels", display::get_num_group_channels)?;
    LuaApiMut::register_function(
        lua,
        "GetChannelDisplayInfo",
        display::get_channel_display_info,
    )?;
    display::register_all(lua)?;
    Ok(())
}

fn register_channel_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetChannelList", get_channel_list)?;
    // VERIFIED: each client has these globals (R88h174, the Classic captures); ChatFrame.lua of Wrath
    // calls them.
    LuaApiMut::register_function(lua, "ListChannels", list_channels)?;
    LuaApiMut::register_function(lua, "ListChannelByName", list_channel_by_name)?;
    LuaApiMut::register_function(lua, "GetChannelName", get_channel_name)?;
    LuaApiMut::register_function(lua, "EnumerateServerChannels", enumerate_server_channels)?;
    LuaApiMut::register_function(lua, "JoinChannelByName", join_channel_by_name)?;
    LuaApiMut::register_function(lua, "JoinTemporaryChannel", join_temporary_channel)?;
    LuaApiMut::register_function(lua, "ChannelLeave", channel_leave)?;
    LuaApiMut::register_function(lua, "ChannelBan", channel_ban)?;
    LuaApiMut::register_function(lua, "ChannelInvite", channel_invite)?;
    LuaApiMut::register_function(lua, "ChannelKick", channel_kick)?;
    LuaApiMut::register_function(lua, "ChannelModerator", channel_moderator)?;
    LuaApiMut::register_function(lua, "ChannelUnmoderator", channel_unmoderator)?;
    LuaApiMut::register_function(lua, "SwapChatChannelLinks", swap_chat_channel_links)?;
    register_display_channel_queries(lua)?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_channel_globals(lua)?;
    super::real::channel_invites::register(lua)?;
    let state = lua.state_mut();
    register_chat_info_namespace(state)?;
    Ok(())
}
