//! Wrath globals of services that the simulator does not have: the old voice chat, the help tickets
//! and the client's own debug tools.
//!
//! Each query gives the answer of a client without that service. INFERRED from the stock callers.

use crate::c_api::helpers::{checked, push_false};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

const FUNCTIONS: &[(&str, RustFn)] = &[
    // `BasicControls.xml:14`: "Debugging information for internal use".
    ("debuginfo", checked::<()>),
    ("GetActiveVoiceChannel", checked::<()>),
    // 3.x sells no skill points (`SkillFrame.lua:404,440` only keeps the number).
    ("GetAdjustedSkillPoints", zero),
    ("GetGMTicket", checked::<()>),
    ("GetNumVoiceSessionMembersBySessionID", zero),
    ("GetNumVoiceSessions", zero),
    ("GetVoiceCurrentSessionID", checked::<()>),
    ("GetVoiceSessionInfo", checked::<i32>),
    // The pings of group members on the world map.
    ("InitWorldMapPing", checked::<Val>),
    ("IsVoiceChatAllowedByServer", push_false::<()>),
    ("IsVoiceChatEnabled", push_false::<()>),
    // The simulator keeps no saved variables of FrameXML (`ChannelFrame.lua:750`).
    ("RegisterForSave", checked::<String>),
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
