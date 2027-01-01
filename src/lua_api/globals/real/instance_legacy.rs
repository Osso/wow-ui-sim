use rilua::{Lua, LuaApiMut, LuaResult};
use sim_quests::lua_api::globals::real::instance_legacy::reset_instances;

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetBaseDifficultyID",
        crate::c_api::c_encounter_journal_difficulty::get_base_difficulty_id,
    )?;
    LuaApiMut::register_function(lua, "ResetInstances", reset_instances)
}
