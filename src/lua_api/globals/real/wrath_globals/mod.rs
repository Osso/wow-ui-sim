//! Wrath globals over models that other clients reach through `C_*` or modern globals.
//!
//! A reader here keeps no state. It takes the arguments and gives the return order of the
//! Wrath FrameXML consumer. Each panel group has one file with its own tables.

use sim_base::lua_api::globals::real::wrath_globals::Functions;
use sim_system::lua_api::globals::real::wrath_globals::flag_argument;
use sim_system::lua_api::globals::real::wrath_globals::register_group;
mod bindings;
mod character;
mod equipment_sets;
mod interface_options;
mod knowledge_base;
pub(crate) mod macros;
mod quest_actions;
mod quest_log;
mod quest_rewards;
pub(crate) mod roster_events;
mod runes;
mod social;
mod social_guild;
mod social_quest;
mod spellbook;
mod standard_names;
mod unit_menu;
mod video_options;
mod world_trade;
use rilua::LuaApiMut;
pub(crate) use world_trade::register_blob_methods;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_group(lua, bindings::FUNCTIONS, bindings::ALIASES)?;
    register_group(lua, character::FUNCTIONS, character::ALIASES)?;
    register_group(lua, equipment_sets::FUNCTIONS, equipment_sets::ALIASES)?;
    register_group(
        lua,
        interface_options::FUNCTIONS,
        interface_options::ALIASES,
    )?;
    register_group(lua, knowledge_base::FUNCTIONS, knowledge_base::ALIASES)?;
    register_group(lua, macros::FUNCTIONS, macros::ALIASES)?;
    register_group(lua, spellbook::FUNCTIONS, spellbook::ALIASES)?;
    register_group(lua, world_trade::FUNCTIONS, world_trade::ALIASES)?;
    register_group(lua, social_quest::FUNCTIONS, social_quest::ALIASES)?;
    register_group(lua, video_options::FUNCTIONS, video_options::ALIASES)?;
    standard_names::register(lua)?;
    LuaApiMut::register_function(lua, "GetRuneType", runes::rune_type)?;
    super::legacy_quest_log::register_all(lua)?;
    Ok(())
}
