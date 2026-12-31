use crate::lua_api::globals::{
    channel_verbs::local_chat_payload, state_backed_queries::dispatch_event_now,
    unit_misc::guid_for_unit,
};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::state::EmoteRequest;
use crate::lua_bridge::FromStack;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::{gc::arena::GcRef, table::Table};

#[cfg(not(feature = "client-wrath"))]
pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail and Forever ChatInfoDocumentation.lua:36,451; Mists, Era and Anniversary have both names.
    table_set_rust_fn_static(state, namespace, "CancelEmote", cancel_emote)?;
    table_set_rust_fn_static(state, namespace, "PerformEmote", perform_emote)
}

#[cfg(not(feature = "client-wrath"))]
fn perform_emote(state: &mut LuaState) -> LuaResult<u32> {
    let token = String::from_stack(state, 1)?;
    let target_name = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if token.eq_ignore_ascii_case("READ") && target_name.is_empty() {
        record_emote_request(state, EmoteRequest::Read)?;
        // The map discards this result. Request observation does not prove acknowledgement.
        state.push(Val::Bool(false));
        return Ok(1);
    }
    let restricted = is_chat_locked_down(state)?;
    if !restricted {
        show_text_emote(state, &token, &target_name)?;
    }
    // The selected original edit box treats a truthy result as restricted.
    state.push(Val::Bool(restricted));
    Ok(1)
}

/// `DoEmote(token, target)` of 3.3.5: `ChatFrame.lua:4055` reads no result.
#[cfg(feature = "client-wrath")]
pub(super) fn do_emote(state: &mut LuaState) -> LuaResult<u32> {
    let token = String::from_stack(state, 1)?;
    let target_name = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    show_text_emote(state, &token, &target_name)?;
    Ok(0)
}

fn show_text_emote(state: &mut LuaState, token: &str, target_name: &str) -> LuaResult<()> {
    match emote_text(token, target_name.trim()) {
        Some(text) => dispatch_text_emote(state, &text),
        None => Ok(()),
    }
}

/// Only the clients with the chat lockdown have the restriction.
#[cfg(chat_lockdown_api)]
fn is_chat_locked_down(state: &LuaState) -> LuaResult<bool> {
    Ok(borrow_state(state)?.chat_messaging_lockdown)
}

#[cfg(not(any(chat_lockdown_api, feature = "client-wrath")))]
fn is_chat_locked_down(_state: &LuaState) -> LuaResult<bool> {
    Ok(false)
}

#[cfg(not(feature = "client-wrath"))]
fn cancel_emote(state: &mut LuaState) -> LuaResult<u32> {
    record_emote_request(state, EmoteRequest::Cancel)?;
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn record_emote_request(state: &mut LuaState, request: EmoteRequest) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    // INFERRED: the logged-in world stands in for an available player and request service.
    if sim.is_logged_in {
        sim.emote_requests.push(request);
    }
    Ok(())
}

// INFERRED local English text; token names are in Mainline/ChatEmoteConstants.lua.
fn emote_text(token: &str, target: &str) -> Option<String> {
    match (token.to_ascii_uppercase().as_str(), target) {
        ("WAVE", "") => Some("You wave.".into()),
        ("CHEER", "") => Some("You cheer!".into()),
        ("DANCE", "") => Some("You dance.".into()),
        ("LAUGH", "") => Some("You laugh.".into()),
        ("WAVE", _) => Some(format!("You wave at {target}.")),
        ("CHEER", _) => Some(format!("You cheer at {target}!")),
        _ => None,
    }
}

fn dispatch_text_emote(state: &mut LuaState, text: &str) -> LuaResult<()> {
    let (player, guid) = {
        let sim = borrow_state(state)?;
        (sim.player.name.clone(), guid_for_unit(&sim, "player"))
    };
    let old_top = state.top;
    let mut payload = local_chat_payload(state);
    state.push(payload[17]);
    for (index, text) in [(0, text), (1, player.as_str()), (11, guid.as_str())] {
        payload[index] = create_string(state, text);
        state.push(payload[index]);
    }
    let result = dispatch_event_now(state, "CHAT_MSG_TEXT_EMOTE", &payload);
    state.top = old_top;
    result
}
