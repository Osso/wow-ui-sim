//! Local chat channel ownership, membership and selection over the joined-channel model.
use crate::lua_api::globals::channel_verbs::join_permanent_channel;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::RustFn;
use sim_frames::lua_api::globals::real::display_channels::display_channel_owner;
use sim_frames::lua_api::globals::real::display_channels::is_moderator;
use sim_frames::lua_api::globals::real::display_channels::is_owner;
use sim_frames::lua_api::globals::real::display_channels::leave_by_id;
use sim_frames::lua_api::globals::real::display_channels::leave_by_name;
use sim_frames::lua_api::globals::real::display_channels::member_count;
#[cfg(classic_client_api)]
use sim_frames::lua_api::globals::real::display_channels::moderates_named;
#[cfg(classic_client_api)]
use sim_frames::lua_api::globals::real::display_channels::owns_named;
#[cfg(feature = "client-wrath")]
use sim_frames::lua_api::globals::real::display_channels::roster_info;
use sim_frames::lua_api::globals::real::display_channels::select_channel;
use sim_frames::lua_api::globals::real::display_channels::selected_channel_id;
use sim_frames::lua_api::globals::real::display_channels::set_owner;
use sim_frames::lua_api::globals::real::display_channels::set_password;
use sim_frames::lua_api::globals::real::display_channels::toggle_announcements;
use sim_frames::lua_api::globals::real::display_channels::unban;

mod rows;
pub(crate) use rows::get_channel_display_info;
pub(crate) use rows::get_num_display_channels;
pub(crate) use rows::get_num_group_channels;
pub(crate) use rows::register_admin;

const QUERIES: &[(&str, RustFn)] = &[
    ("JoinPermanentChannel", join_permanent_channel),
    ("LeaveChannelByName", leave_by_name),
    ("LeaveChannelByLocalID", leave_by_id),
    ("GetNumChannelMembers", member_count),
    ("GetSelectedDisplayChannel", selected_channel_id),
    ("SetSelectedDisplayChannel", select_channel),
    ("IsDisplayChannelModerator", is_moderator),
    ("IsDisplayChannelOwner", is_owner),
    #[cfg(classic_client_api)]
    ("IsChannelModerator", moderates_named),
    #[cfg(classic_client_api)]
    ("IsChannelOwner", owns_named),
    ("SetChannelOwner", set_owner),
    ("DisplayChannelOwner", display_channel_owner),
    ("ChannelUnban", unban),
    ("SetChannelPassword", set_password),
    ("ChannelToggleAnnouncements", toggle_announcements),
    #[cfg(feature = "client-wrath")]
    ("GetChannelRosterInfo", roster_info),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}
