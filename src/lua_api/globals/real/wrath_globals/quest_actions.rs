//! Wrath quest actions: decline, share, manual watch order and Show Map.

use super::flag;
use super::quest_log::{push_number, quest_at_argument, row_argument};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Drop the offered quest and close the dialog.
pub(super) fn decline_quest(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.pending_quest_offer = None;
        sim.gossip.giver_guid = 0;
        sim.gossip.inform_guid = 0;
        sim.gossip.interact_guid = 0;
    }
    dispatch_event_now(state, "QUEST_FINISHED", &[])?;
    Ok(0)
}

pub(super) fn get_quest_log_pushable(state: &mut LuaState) -> LuaResult<u32> {
    let pushable = {
        let sim = borrow_state(state)?;
        quest_at_argument(state, &sim, 1)?.is_some_and(|entry| entry.wrath.is_shareable)
    };
    state.push(flag(pushable));
    Ok(1)
}

/// Records the request for a shareable quest while in a group.
pub(super) fn quest_log_push_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = {
        let sim = borrow_state(state)?;
        quest_at_argument(state, &sim, 1)?
            .filter(|entry| entry.wrath.is_shareable && sim.party_group_active)
            .map(|entry| entry.quest_id)
    };
    if let Some(quest_id) = quest_id {
        borrow_state_mut(state)?
            .quest_log_entries
            .last_share_request = Some(quest_id);
    }
    Ok(0)
}

/// areaID, floor; 0, 0 for a quest without a map.
pub(super) fn get_quest_world_map_area_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let (area, floor) = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .and_then(|entry| entry.wrath.map_area)
        .unwrap_or((0, 0));
    state.push(Val::Num(f64::from(area)));
    state.push(Val::Num(f64::from(floor)));
    Ok(2)
}

/// Watch position of the quest at a log row.
pub(super) fn get_quest_watch_index(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    let position = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        log.wrath_quest_at(row).and_then(|entry| {
            log.manual_watch_ids
                .iter()
                .position(|id| *id == entry.quest_id)
        })
    };
    let Some(position) = position else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_number(state, (position + 1) as f64)
}

/// Move one watch to another position. Positions start at 1.
pub(super) fn shift_quest_watches(state: &mut LuaState) -> LuaResult<u32> {
    let from = row_argument(state, 1)?.wrapping_sub(1);
    let to = row_argument(state, 2)?.wrapping_sub(1);
    let mut sim = borrow_state_mut(state)?;
    let watches = &mut sim.quest_log_entries.manual_watch_ids;
    if from < watches.len() && to < watches.len() {
        let moved = watches.remove(from);
        watches.insert(to, moved);
    }
    Ok(0)
}
