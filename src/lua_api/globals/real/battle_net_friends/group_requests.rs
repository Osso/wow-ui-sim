//! Group-invite and summon requests of the friends panel, on every client but Wrath.
//! No Battle.net server is contacted. INFERRED: each call records its local request.

use super::{friend_at, primary_account};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // The confirmed request repeats the arguments (Retail `QuestSession.lua:679`).
    for name in ["BNRequestInviteFriend", "ConfirmBNRequestInviteFriend"] {
        table_set_rust_fn_static(state, state.global, name, request_group_invite)?;
    }
    table_set_rust_fn_static(state, state.global, "BNSummonFriendByIndex", summon_friend)
}

fn request_group_invite(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let online = sim
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .any(|account| account.game_account_id == id && account.is_online);
    if online {
        sim.legacy_bnet.group_invite_requests.push(id);
    }
    Ok(0)
}

fn summon_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(friend) = friend_at(state, index)? else {
        return Ok(0);
    };
    if primary_account(&friend).is_some_and(|account| account.can_summon) {
        let mut sim = borrow_state_mut(state)?;
        sim.legacy_bnet.summon_requests.push(friend.bnet_account_id);
    }
    Ok(0)
}
