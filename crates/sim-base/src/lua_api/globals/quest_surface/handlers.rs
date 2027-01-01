use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

use super::data::authored_title;

pub fn quest_title_for_id(state: &LuaState, quest_id: i32) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    if let Some(entry) = sim
        .quest_log_entries
        .entries
        .iter()
        .find(|row| row.quest_id == quest_id)
    {
        return Ok(Some(entry.title.clone()));
    }
    Ok(authored_title(quest_id).map(str::to_owned))
}
