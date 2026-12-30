//! Retail, PTR and Forever `C_Club` calls on one message or on the focused member list.

use super::{
    MessageId, build_message_id_table, dynamic_message_id, is_guild_stream_arg,
    message_id_from_stack, push_messages, resolved_guild_messages,
};
use crate::c_api::club_members::{read_club, string_arg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let functions: &[(&str, rilua::RustFn)] = &[
        (
            "CanResolvePlayerLocationFromClubMessageData",
            can_resolve_author,
        ),
        ("DestroyMessage", destroy_message),
        ("EditMessage", edit_message),
        ("GetInfoFromLastCommunityChatLine", last_community_chat_line),
        ("GetMessagesInRange", messages_in_range),
        ("UnfocusMembers", unfocus_members),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// VERIFIED (clean-room 508-B): the supplied identity is examined; a miss gives false.
/// INFERRED: each message of the stream has a known author.
fn can_resolve_author(state: &mut LuaState) -> LuaResult<u32> {
    let id = MessageId {
        epoch: f64::from_stack(state, 3)? as i64,
        position: f64::from_stack(state, 4)? as i64,
    };
    let known = message_exists(state, id)?;
    state.push(Val::Bool(known));
    Ok(1)
}

fn message_exists(state: &mut LuaState, id: MessageId) -> LuaResult<bool> {
    let in_stream = is_guild_stream_arg(state);
    Ok(in_stream
        && resolved_guild_messages(state)?
            .iter()
            .any(|message| message.id == id))
}

/// VERIFIED (508-B): an unknown club gives `CLUB_ERROR(26, 1, 1)` in the call, and an unknown
/// message gives 26, 1 and the type of the club.
/// The server refuses a deletion without the privilege, and no club role of the simulator has it
/// for the guild stream, the only stream with messages. UNKNOWN: the reply, so none is sent.
fn destroy_message(state: &mut LuaState) -> LuaResult<u32> {
    const ACTION_DESTROY_MESSAGE: f64 = 26.0;
    known_message(state, ACTION_DESTROY_MESSAGE)?;
    Ok(0)
}

/// The message of argument 3, or the `CLUB_ERROR` of the action.
fn known_message(state: &mut LuaState, action: f64) -> LuaResult<Option<MessageId>> {
    const ERROR: f64 = 1.0;
    const UNKNOWN_CLUB_TYPE: u8 = 1;
    let club_type = read_club(state)?.map(|club| club.club_type);
    if let Some(id) = message_id_from_stack(state, 3)
        && club_type.is_some()
        && message_exists(state, id)?
    {
        return Ok(Some(id));
    }
    let club_type = Val::Num(f64::from(club_type.unwrap_or(UNKNOWN_CLUB_TYPE)));
    let arguments = [Val::Num(action), Val::Num(ERROR), club_type];
    dispatch_event_now(state, "CLUB_ERROR", &arguments)?;
    Ok(None)
}

/// INFERRED: the errors of `DestroyMessage`; the server accepts the change of an own message
/// and sends `CLUB_MESSAGE_UPDATED`. Only the sent messages are messages of the player.
fn edit_message(state: &mut LuaState) -> LuaResult<u32> {
    const ACTION_EDIT_MESSAGE: f64 = 25.0;
    let text = String::from_stack(state, 4)?;
    let Some(id) = known_message(state, ACTION_EDIT_MESSAGE)? else {
        return Ok(0);
    };
    let is_own = {
        let mut sim = borrow_state_mut(state)?;
        let mut sent = sim.world.guild_chat_messages.iter_mut().enumerate();
        match sent.find(|(index, _)| dynamic_message_id(*index) == id) {
            Some((_, message)) => {
                message.content = text;
                true
            }
            None => false,
        }
    };
    if is_own {
        let message_id = build_message_id_table(state, id);
        let arguments = [stack_val(state, 1), stack_val(state, 2), message_id];
        dispatch_event_now(state, "CLUB_MESSAGE_UPDATED", &arguments)?;
    }
    Ok(0)
}

/// `GetMessagesInRange(clubId, streamId, oldest, newest)`, both ends included as in the ranges
/// of `GetMessageRanges`.
fn messages_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let range = message_id_from_stack(state, 3).zip(message_id_from_stack(state, 4));
    let (true, Some((oldest, newest))) = (is_guild_stream_arg(state), range) else {
        let empty = create_table(state);
        state.push(empty);
        return Ok(1);
    };
    let mut messages = resolved_guild_messages(state)?;
    messages.retain(|message| (oldest..=newest).contains(&message.id));
    push_messages(state, &messages)
}

/// VERIFIED (508-B): before the first community line there is no result. The simulator sends no
/// `CHAT_MSG_COMMUNITIES_CHANNEL`.
fn last_community_chat_line(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// The simulator always has the complete member lists, so `FocusMembers` requests nothing and
/// there is no request to end.
fn unfocus_members(state: &mut LuaState) -> LuaResult<u32> {
    string_arg(state, 1)?;
    Ok(0)
}
