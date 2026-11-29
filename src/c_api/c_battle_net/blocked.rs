//! Shared legacy and namespace mutations for the supplied Battle.net block list.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::BnetBlockedEntry;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn set_blocked(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let blocked = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        update_blocked(&mut sim, id, blocked)
    };
    if changed {
        dispatch_event_now(state, "BN_BLOCK_LIST_UPDATED", &[])?;
    }
    Ok(0)
}

fn update_blocked(sim: &mut SimState, id: i32, blocked: bool) -> bool {
    let existing = sim
        .bnet_blocked_entries
        .iter()
        .position(|entry| entry.blocked_id == id);
    match (existing, blocked) {
        (Some(index), false) => {
            sim.bnet_blocked_entries.remove(index);
            if sim.selected_bnet_block == Some(id) {
                sim.selected_bnet_block = None;
            }
            true
        }
        (None, true) => add_blocked(sim, id),
        _ => false,
    }
}

fn add_blocked(sim: &mut SimState, id: i32) -> bool {
    let name = sim
        .bnet_friends
        .iter()
        .find(|friend| friend.bnet_account_id == id)
        .map(|friend| friend.account_name.clone())
        .or_else(|| {
            sim.bnet_friend_invites
                .iter()
                .find(|invite| invite.invite_id == id)
                .map(|invite| invite.account_name.clone())
        });
    let Some(name) = name else {
        return false;
    };
    sim.bnet_blocked_entries.push(BnetBlockedEntry {
        blocked_id: id,
        name,
    });
    true
}
