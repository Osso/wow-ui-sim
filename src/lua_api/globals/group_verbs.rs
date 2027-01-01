use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::lua_api::globals::group_verbs::accept_group;
#[cfg(not(feature = "client-wrath"))]
use sim_social::lua_api::globals::group_verbs::can_convert_to_party;
use sim_social::lua_api::globals::group_verbs::can_convert_to_raid;
use sim_social::lua_api::globals::group_verbs::decline_group;
pub(crate) use sim_social::lua_api::globals::group_verbs::expire_ready_check;
use sim_social::lua_api::globals::group_verbs::get_ready_check_status;
use sim_social::lua_api::globals::group_verbs::get_ready_check_time_left;
use sim_social::lua_api::globals::group_verbs::invite_to_group;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_social::lua_api::globals::group_verbs::invite_unit;
use sim_social::lua_api::globals::group_verbs::kick_unit;
use sim_social::lua_api::globals::group_verbs::leave_party;
use sim_social::lua_api::globals::group_verbs::ready_check;
use sim_social::lua_api::globals::group_verbs::remove_from_party;
use sim_social::lua_api::globals::group_verbs::set_group_kind;
pub(super) use sim_social::lua_api::globals::group_verbs::set_party_invite;
#[cfg(not(feature = "retail-12-0-7"))]
pub(crate) use sim_social::lua_api::globals::group_verbs::uninvite_unit;

/// `C_PartyInfo.ConvertToRaid`, and the global of Wrath, Mists, Era and Anniversary.
pub(crate) fn convert_to_raid(state: &mut LuaState) -> LuaResult<u32> {
    let converts = can_convert_to_raid(&*borrow_state(state)?);
    if converts {
        convert_group(state, true)?;
    }
    Ok(0)
}

/// `C_PartyInfo.ConvertToParty`, and the global of Mists, Era and Anniversary.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn convert_to_party(state: &mut LuaState) -> LuaResult<u32> {
    let converts = can_convert_to_party(&*borrow_state(state)?);
    if converts {
        convert_group(state, false)?;
    }
    Ok(0)
}

/// The simulator is the server too: an accepted request changes the group at once and gives the
/// chat line and the events of the group update (docs/specs/party-conversion.md).
fn convert_group(state: &mut LuaState, to_raid: bool) -> LuaResult<()> {
    set_group_kind(&mut *borrow_state_mut(state)?, to_raid);
    if cfg!(feature = "client-wrath") {
        // The other messages of 3.3.5 are UNKNOWN.
        return dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[]);
    }
    let line = if to_raid {
        "ERR_PARTY_CONVERTED_TO_RAID"
    } else {
        "ERR_RAID_CONVERTED_TO_PARTY"
    };
    super::channel_verbs::publish_system_line(state, line, None)?;
    #[cfg(modern_retail_api)]
    super::real::difficulty_selection::announce_converted_group(state, to_raid)?;
    dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    dispatch_event_now(state, "PLAYER_ROLES_ASSIGNED", &[])
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "InviteToGroup", invite_to_group)?;
    LuaApiMut::register_function(lua, "AcceptGroup", accept_group)?;
    LuaApiMut::register_function(lua, "DeclineGroup", decline_group)?;
    LuaApiMut::register_function(lua, "LeaveParty", leave_party)?;
    LuaApiMut::register_function(lua, "RemoveFromParty", remove_from_party)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    LuaApiMut::register_function(lua, "UninviteUnit", uninvite_unit)?;
    LuaApiMut::register_function(lua, "KickUnit", kick_unit)?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "ConvertToRaid", convert_to_raid)?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "ConvertToParty", convert_to_party)?;
    LuaApiMut::register_function(lua, "ReadyCheck", ready_check)?;
    LuaApiMut::register_function(lua, "GetReadyCheckStatus", get_ready_check_status)?;
    LuaApiMut::register_function(lua, "GetReadyCheckTimeLeft", get_ready_check_time_left)?;
    crate::c_api::raid_subgroups::register(lua)?;
    Ok(())
}
