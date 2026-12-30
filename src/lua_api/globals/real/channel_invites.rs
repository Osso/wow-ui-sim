//! Incoming channel invites and the original popup's decline response.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{Lua, LuaApiMut, LuaResult, vm::state::LuaState};

pub(crate) fn register(lua: &mut Lua) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(()); // The dialog of 3.3.5 calls `DeclineInvite`.
    }
    LuaApiMut::register_function(lua, "DeclineChannelInvite", decline)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("ReceiveChatChannelInvite", receive)
}

// INFERRED: consume the pending invite by the same channel name the original
// CHANNEL_INVITE_REQUEST handler receives. Do not change channel membership.
fn decline(state: &mut LuaState) -> LuaResult<u32> {
    let channel = String::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .pending_chat_channel_invites
        .remove(&channel);
    Ok(0)
}

fn receive(state: &mut LuaState) -> LuaResult<u32> {
    let channel = String::from_stack(state, 1)?;
    let inviter = String::from_stack(state, 2)?;
    if channel.is_empty() || inviter.is_empty() {
        return Err(rilua::runtime_error(
            "ReceiveChatChannelInvite: expected a channel and inviter",
        ));
    }
    borrow_state_mut(state)?
        .pending_chat_channel_invites
        .insert(channel.clone());
    let args = [
        create_string(state, &channel),
        create_string(state, &inviter),
    ];
    dispatch_event_now(state, "CHANNEL_INVITE_REQUEST", &args)?;
    Ok(0)
}
