//! The prepared faction rewards of the selected quest-log entry, and the daily quests of the player.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::{LuaResult, Val, vm::state::LuaState};
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn prepare_selected_reward_factions(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let selected = sim.selected_quest_log_id;
    sim.quest_log_entries.process_reward_factions(selected);
    Ok(0)
}

pub fn get_num_quest_log_reward_factions(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .quest_log_entries
        .processed_reward_factions
        .len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Two zeros for a row without a reward.
pub(super) fn push_reward_faction(state: &mut LuaState, index: Option<usize>) -> LuaResult<u32> {
    let (id, amount) = {
        let sim = borrow_state(state)?;
        let rows = &sim.quest_log_entries.processed_reward_factions;
        index.and_then(|index| rows.get(index).copied())
    }
    .unwrap_or((0, 0));
    state.push(Val::Num(id.into()));
    state.push(Val::Num(amount.into()));
    Ok(2)
}

/// `GetQuestLogRewardFactionInfo(index)`: the index of the reward row. VERIFIED (clean-room 542):
/// the client subtracts one before it truncates, so 0.5 is the first row.
#[cfg(modern_retail_api)]
pub fn get_reward_faction_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
    let argument = crate::lua_bridge::stack_val(state, 1);
    let index = coerce_number(state, argument).ok_or_else(|| {
        plain_usage_error(state, "Usage: GetQuestLogRewardFactionInfo(questIndex)")
    })?;
    push_reward_faction(state, usize::try_from((index - 1.0) as i64).ok())
}

pub fn get_daily_quests_completed(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .quest_log_entries
        .daily_quest_ids
        .iter()
        .filter(|id| **id != 0)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}
