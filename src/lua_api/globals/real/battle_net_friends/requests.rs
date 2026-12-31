//! Battle.net friend requests by name and by the ID of a friend of a friend.
//! No Battle.net server is contacted. INFERRED: each call records its local request.

use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "BNSendFriendInvite", send_invite)?;
    register_by_id(state)
}

pub(super) fn register_by_id(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "BNSendFriendInviteByID",
        send_invite_by_id,
    )
}

/// Records one outgoing request for each recipient.
pub(super) fn record_invite(sim: &mut SimState, recipient: &str, message: String) {
    let recipient = recipient.trim();
    let sent = sim
        .bnet_outgoing_friend_requests
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case(recipient));
    if !recipient.is_empty() && !sent {
        sim.bnet_outgoing_friend_requests
            .push((recipient.to_string(), message));
    }
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
fn send_invite(state: &mut LuaState) -> LuaResult<u32> {
    let recipient = String::from_stack(state, 1)?;
    let message = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    record_invite(&mut *borrow_state_mut(state)?, &recipient, message);
    Ok(0)
}

/// The ID comes from `BNGetFOFInfo`.
fn send_invite_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let message = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    let name = sim
        .world
        .friend_of_friend_rows
        .values()
        .flatten()
        .find(|row| row.id == id)
        .map(|row| row.account_name.clone());
    if let Some(name) = name {
        record_invite(&mut sim, &name, message);
    }
    Ok(0)
}
