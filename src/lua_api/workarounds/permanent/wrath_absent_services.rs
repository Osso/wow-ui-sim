//! Wrath globals of services that the simulator does not have: the old voice chat, the help tickets,
//! the raid browser of other players and the client's own debug tools.
//!
//! Each query gives the answer of a client without that service. INFERRED from the stock callers.

use crate::c_api::helpers::{checked, push_false};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

const FUNCTIONS: &[(&str, RustFn)] = &[
    // No battlemaster window is open. The client sends `BATTLEFIELDS_CLOSED` only for an open one.
    ("CloseBattlefield", checked::<()>),
    // `BasicControls.xml:14`: "Debugging information for internal use".
    ("debuginfo", checked::<()>),
    ("GetActiveVoiceChannel", checked::<()>),
    // 3.x sells no skill points (`SkillFrame.lua:404,440` only keeps the number).
    ("GetAdjustedSkillPoints", zero),
    ("GetGMTicket", checked::<()>),
    ("GetNumVoiceSessionMembersBySessionID", zero),
    ("GetNumVoiceSessions", zero),
    // The server sends the score rows at the top of the screen.
    ("GetNumWorldStateUI", zero),
    ("GetVoiceCurrentSessionID", checked::<()>),
    ("GetVoiceSessionInfo", checked::<i32>),
    // The pings of group members on the world map.
    ("InitWorldMapPing", checked::<Val>),
    ("IsListedInLFR", push_false::<()>),
    ("IsVoiceChatAllowedByServer", push_false::<()>),
    ("IsVoiceChatEnabled", push_false::<()>),
    ("RefreshLFGList", checked::<()>),
    // The simulator keeps no saved variables of FrameXML (`ChannelFrame.lua:750`).
    ("RegisterForSave", checked::<String>),
    ("SearchLFGGetEncounterResults", checked::<(i32, i32)>),
    ("SearchLFGGetJoinedID", searched_raid),
    ("SearchLFGGetNumResults", |state| {
        zero(state)?;
        zero(state)?;
        Ok(2)
    }),
    ("SearchLFGGetPartyResults", checked::<(i32, i32)>),
    ("SearchLFGGetResults", checked::<i32>),
    ("SearchLFGJoin", search_raid),
    ("SearchLFGLeave", leave_search),
    ("SearchLFGSort", checked::<String>),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn zero(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// `SearchLFGJoin(typeID, lfgID)`: the raid stays selected in the browser; no player is listed.
fn search_raid(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    let raid = i32::from_stack(state, 2)?;
    borrow_state_mut(state)?.wrath_legacy.searched_raid = Some(raid);
    Ok(0)
}

fn leave_search(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.wrath_legacy.searched_raid = None;
    Ok(0)
}

fn searched_raid(state: &mut LuaState) -> LuaResult<u32> {
    let raid = borrow_state(state)?.wrath_legacy.searched_raid;
    state.push(raid.map_or(Val::Nil, |raid| Val::Num(f64::from(raid))));
    Ok(1)
}
