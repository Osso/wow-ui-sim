//! The local Away (`AFK`) and Busy (`DND`) status. The server part of a change
//! is answered at once: see `docs/specs/slash-afk-status.md`.

use super::channel_verbs::publish_system_line;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, val_to_string,
};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Tokens that can name the local player.
const SELF_TOKENS: [&str; 5] = ["player", "target", "focus", "mouseover", "raid1"];

/// Applies `SendChatMessage(text, chat_type)`. Returns false for other chat types.
pub(super) fn send_status(state: &mut LuaState, chat_type: &str, text: &str) -> LuaResult<bool> {
    let before = flags(state)?;
    match chat_type {
        "AFK" => send_away(state, text, before)?,
        "DND" => send_busy(state, text, before)?,
        _ => return Ok(false),
    }
    if flags(state)? != before {
        publish_flags_changed(state)?;
    }
    Ok(true)
}

/// `(away, busy)`.
fn flags(state: &LuaState) -> LuaResult<(bool, bool)> {
    let sim = borrow_state(state)?;
    Ok((
        sim.player.afk_message.is_some(),
        sim.player.dnd_message.is_some(),
    ))
}

/// New text while Away replaces the message without a second system line.
fn send_away(state: &mut LuaState, text: &str, (away, busy): (bool, bool)) -> LuaResult<()> {
    if away && text.is_empty() {
        return clear_away(state);
    }
    if busy {
        clear_busy(state)?;
    }
    let message = message_or_default(state, text, "DEFAULT_AFK_MESSAGE");
    borrow_state_mut(state)?.player.afk_message = Some(message.clone());
    if away {
        return Ok(());
    }
    publish_system_line(state, "MARKED_AFK_MESSAGE", Some(&message))
}

/// Busy clears Away only with CVar `autoClearAFK`.
fn send_busy(state: &mut LuaState, text: &str, (away, busy): (bool, bool)) -> LuaResult<()> {
    if busy && text.is_empty() {
        return clear_busy(state);
    }
    if away && borrow_state(state)?.cvars.get_bool("autoClearAFK") {
        clear_away(state)?;
    }
    let message = message_or_default(state, text, "DEFAULT_DND_MESSAGE");
    borrow_state_mut(state)?.player.dnd_message = Some(message.clone());
    publish_system_line(state, "MARKED_DND", Some(&message))
}

fn clear_away(state: &mut LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?.player.afk_message = None;
    publish_system_line(state, "CLEARED_AFK", None)
}

fn clear_busy(state: &mut LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?.player.dnd_message = None;
    publish_system_line(state, "CLEARED_DND", None)
}

fn message_or_default(state: &mut LuaState, text: &str, default_key: &str) -> String {
    if !text.is_empty() {
        return text.to_owned();
    }
    let message = table_get(state, Val::Table(state.global), default_key);
    val_to_string(state, message).unwrap_or_default()
}

/// One `PLAYER_FLAGS_CHANGED` for each token that names the player.
fn publish_flags_changed(state: &mut LuaState) -> LuaResult<()> {
    let tokens: Vec<&str> = {
        let sim = borrow_state(state)?;
        SELF_TOKENS
            .into_iter()
            .filter(|token| super::unit_misc::is_local_player_unit(&sim, token))
            .collect()
    };
    for token in tokens {
        let unit = create_string(state, token);
        super::state_backed_queries::dispatch_event_now(state, "PLAYER_FLAGS_CHANGED", &[unit])?;
    }
    Ok(())
}

/// `IsChatAFK` and `IsChatDND`. UNKNOWN: Wrath has no evidence of them.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn register_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use rilua::LuaApiMut;

    LuaApiMut::register_function(lua, "IsChatAFK", is_chat_afk)?;
    LuaApiMut::register_function(lua, "IsChatDND", is_chat_dnd)?;
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
fn is_chat_afk(state: &mut LuaState) -> LuaResult<u32> {
    let (away, _) = flags(state)?;
    state.push(Val::Bool(away));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn is_chat_dnd(state: &mut LuaState) -> LuaResult<u32> {
    let (_, busy) = flags(state)?;
    state.push(Val::Bool(busy));
    Ok(1)
}
