//! The reward values that the stock Mists offer panel reads before it makes any
//! reward row (`Wrath/QuestInfo.lua:488,494,496`). The dialog quest is the selected quest.

use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::QuestLogEntry;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumRewardCurrencies", count_dialog_currencies)?;
    LuaApiMut::register_function(lua, "GetRewardArenaPoints", arena_points)?;
    LuaApiMut::register_function(lua, "GetRewardTalentPoints", talent_points)?;
    Ok(())
}

/// Pushes one reward value of the selected quest, 0 without one.
fn push_selected_value(state: &mut LuaState, value: fn(&QuestLogEntry) -> u32) -> LuaResult<u32> {
    let found = {
        let sim = borrow_state(state)?;
        let quest_id = sim.selected_quest_log_id.unwrap_or(0) as i32;
        let mut entries = sim.quest_log_entries.entries.iter();
        entries
            .find(|entry| entry.quest_id == quest_id)
            .map_or(0, value)
    };
    state.push(Val::Num(f64::from(found)));
    Ok(1)
}

fn count_dialog_currencies(state: &mut LuaState) -> LuaResult<u32> {
    push_selected_value(state, |entry| entry.currency_rewards.len() as u32)
}

fn arena_points(state: &mut LuaState) -> LuaResult<u32> {
    push_selected_value(state, |entry| entry.reward_arena_points)
}

fn talent_points(state: &mut LuaState) -> LuaResult<u32> {
    push_selected_value(state, |entry| entry.reward_talents)
}
