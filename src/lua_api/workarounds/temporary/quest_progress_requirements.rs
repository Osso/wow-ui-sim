//! Wrath-only quest offer auto-accept default. The progress dialog requirements are
//! modeled for every client in `real::quest_dialog`.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // No supplied quest auto-accept flag. Retire when that model lands.
    LuaApiMut::register_function(lua, "QuestGetAutoAccept", ordinary_quest_flag)?;
    Ok(())
}

fn ordinary_quest_flag(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
