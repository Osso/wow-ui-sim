use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// VERIFIED (508-B): before the first community line there is no result. The simulator sends no
/// `CHAT_MSG_COMMUNITIES_CHANNEL`.
pub fn last_community_chat_line(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
