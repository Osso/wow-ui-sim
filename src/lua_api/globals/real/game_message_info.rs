//! Host-supplied game-message metadata and measured Forever message rows.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::LuaResult;
use sim_system::lua_api::globals::real::game_message_info::not_while_dead_error;
use sim_system::lua_api::globals::real::game_message_info::query;
pub(crate) use sim_system::lua_api::globals::real::game_message_info::register_admin;
use sim_system::lua_api::globals::real::game_message_info::register_forever;
use sim_system::lua_api::globals::real::game_message_info::register_quest_choice_error;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if ACTIVE == ClientProfile::WowForever {
        return register_forever(lua);
    }
    // The stock complete button without a choice (`QuestFrame.lua`).
    if cfg!(classic_client_api) || crate::client_profile::ACTIVE.uses_retail_model() {
        register_quest_choice_error(lua)?;
    }
    if cfg!(classic_client_api) {
        // Consumer on Mists, Era and Anniversary: `Classic/UIErrorsFrame.lua:142`.
        return rilua::LuaApiMut::register_function(lua, "GetGameMessageInfo", query);
    }
    if crate::client_profile::ACTIVE.uses_retail_model() {
        rilua::LuaApiMut::register_function(lua, "NotWhileDeadError", not_while_dead_error)?;
    }
    crate::c_api::register_global_function_from_r88y(lua, "GetGameMessageInfo", query)
}
