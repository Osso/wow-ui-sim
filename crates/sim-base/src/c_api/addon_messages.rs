use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::MessageLogEntry;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Enum.SendAddonMessageResult values from pinned ChatConstantsDocumentation.
pub const SUCCESS: u32 = 0;
pub const INVALID_PREFIX: u32 = 1;
pub const INVALID_MESSAGE: u32 = 2;
const INVALID_CHAT_TYPE: u32 = 4;
const NOT_IN_GROUP: u32 = 5;
const TARGET_REQUIRED: u32 = 6;
pub const GENERAL_ERROR: u32 = 9;
const NOT_IN_GUILD: u32 = 10;
pub const CHAT_BYTE_LIMIT: usize = 255;

/// Routing/result mappings are inferred, using the existing group/guild model.
pub fn validate_chat_routing(sim: &SimState, channel: &str, target: &str) -> u32 {
    match channel {
        "PARTY" if !sim.party_group_active => NOT_IN_GROUP,
        "RAID" if !crate::lua_api::globals::unit_api::is_raid_group(sim) => NOT_IN_GROUP,
        "GUILD" if sim.world.guild_name.is_none() => NOT_IN_GUILD,
        "WHISPER" if target.is_empty() => TARGET_REQUIRED,
        "PARTY" | "RAID" | "GUILD" | "WHISPER" => SUCCESS,
        "CHANNEL" | "INSTANCE_CHAT" => GENERAL_ERROR,
        _ => INVALID_CHAT_TYPE,
    }
}

pub fn append_record(
    state: &mut LuaState,
    kind: &str,
    prefix: String,
    message: String,
    channel: String,
    target: String,
) -> LuaResult<()> {
    borrow_state_mut(state)?.message_log.push(MessageLogEntry {
        kind: kind.into(),
        prefix,
        message,
        channel,
        target,
    });
    Ok(())
}

pub fn push_result(state: &mut LuaState, result: u32) -> LuaResult<u32> {
    state.push(Val::Num(result as f64));
    Ok(1)
}
