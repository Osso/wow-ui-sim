//! Wrath-only quest offer flag defaults. The progress dialog requirements are
//! modeled for every client in `real::quest_dialog`.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    for name in ["QuestFlagsPVP", "QuestGetAutoAccept"] {
        // Missing supplied quest PvP/auto-accept flags. Retire when that model lands.
        LuaApiMut::register_function(lua, name, ordinary_quest_flag)?;
    }
    Ok(())
}

fn ordinary_quest_flag(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
