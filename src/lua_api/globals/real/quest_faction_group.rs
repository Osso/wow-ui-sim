use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
use rilua::Val;
use sim_quests::lua_api::globals::real::quest_faction_group::FUNCTION_NAME;
use sim_quests::lua_api::globals::real::quest_faction_group::get_quest_faction_group;
pub(crate) use sim_quests::lua_api::globals::real::quest_faction_group::register_all;

pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) {
    let mut lua = env.lua.borrow_mut();
    let registration = if is_glue {
        LuaApiMut::set_global_val(&mut *lua, FUNCTION_NAME, Val::Nil)
    } else {
        LuaApiMut::register_function(&mut *lua, FUNCTION_NAME, get_quest_faction_group)
    };
    registration.expect("register Game-only GetQuestFactionGroup");
}
