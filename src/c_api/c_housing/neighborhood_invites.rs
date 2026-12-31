//! Invitations that a manager sends from the neighborhood bulletin board.
//!
//! VERIFIED: the calls and their reply events (`HousingNeighborhoodUIDocumentation.lua`).
//! INFERRED: the housing service accepts each request. It also answers a second invitation of
//! the same player with success (comment in `Blizzard_HousingBulletinBoard.lua`).

use super::service_requests::{HousingRequest, Reply, request_reply, send};
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

/// `Enum.NeighborhoodInviteResult.Success`.
const SUCCESS: Val = Val::Num(0.0);

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, RustFn)] = &[
        ("InvitePlayerToNeighborhood", invite),
        ("CancelInviteToNeighborhood", cancel),
        ("RequestPendingNeighborhoodInvites", request_open),
    ];
    let namespace = ensure_namespace(state, "C_HousingNeighborhood")?;
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn is_same_player(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

fn invite(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let open = &mut sim.housing.service.open_invites;
        if !open.iter().any(|invited| is_same_player(invited, &name)) {
            open.push(name.clone());
        }
    }
    send(state, HousingRequest::InvitePlayer(name))?;
    request_reply(state, Reply::Invited)
}

fn cancel(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .service
        .open_invites
        .retain(|invited| !is_same_player(invited, &name));
    send(state, HousingRequest::CancelInvite(name.clone()))?;
    request_reply(state, Reply::InviteCancelled(name))
}

fn request_open(state: &mut LuaState) -> LuaResult<u32> {
    request_reply(state, Reply::OpenInvites)
}

pub(super) fn publish_invited(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "NEIGHBORHOOD_INVITE_RESPONSE", &[SUCCESS])
}

pub(super) fn publish_cancelled(state: &mut LuaState, name: &str) -> LuaResult<()> {
    let name = create_string(state, name);
    dispatch_event_now(
        state,
        "CANCEL_NEIGHBORHOOD_INVITE_RESPONSE",
        &[SUCCESS, name],
    )
}

pub(super) fn publish_open(state: &mut LuaState) -> LuaResult<()> {
    let names = borrow_state(state)?.housing.service.open_invites.clone();
    let saved_top = state.top;
    let list = create_table(state);
    state.push(list);
    for (index, name) in (1..).zip(&names) {
        let name = create_string(state, name);
        set_table_array(state, list, index, name);
    }
    let event = "PENDING_NEIGHBORHOOD_INVITES_RECIEVED";
    let result = dispatch_event_now(state, event, &[SUCCESS, list]);
    state.top = saved_top;
    result
}
