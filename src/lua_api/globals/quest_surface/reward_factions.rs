//! Prepare legacy faction rewards from the selected quest-log entry.

use crate::lua_api::methods::borrow_state_mut;
use rilua::{LuaResult, vm::state::LuaState};

pub(super) fn prepare_selected_reward_factions(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let selected = sim.selected_quest_log_id;
    sim.quest_log_entries.process_reward_factions(selected);
    Ok(0)
}
