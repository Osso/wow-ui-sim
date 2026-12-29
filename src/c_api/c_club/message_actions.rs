//! Retail, PTR and Forever `C_Club` calls on one message or on the focused member list.

use super::{MessageId, is_guild_stream_arg, message_id_from_stack, resolved_guild_messages};
use crate::c_api::club_members::{read_club, string_arg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let functions: &[(&str, rilua::RustFn)] = &[
        (
            "CanResolvePlayerLocationFromClubMessageData",
            can_resolve_author,
        ),
        ("DestroyMessage", destroy_message),
        ("GetInfoFromLastCommunityChatLine", last_community_chat_line),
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
    const ERROR: f64 = 1.0;
    const UNKNOWN_CLUB_TYPE: u8 = 1;
    let club_type = read_club(state)?.map(|club| club.club_type);
    let known = match message_id_from_stack(state, 3) {
        Some(id) => message_exists(state, id)?,
        None => false,
    };
    if club_type.is_none() || !known {
        let club_type = Val::Num(f64::from(club_type.unwrap_or(UNKNOWN_CLUB_TYPE)));
        let arguments = [Val::Num(ACTION_DESTROY_MESSAGE), Val::Num(ERROR), club_type];
        dispatch_event_now(state, "CLUB_ERROR", &arguments)?;
    }
    Ok(0)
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
