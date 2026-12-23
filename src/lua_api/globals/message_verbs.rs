//! Auction / message verbs: `CancelAuction`, `SendAddonMessage`,
//! `SendChatMessage`.
//!
//! Migrates 3 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `CancelAuction(index)` — fires `AUCTION_CANCELED` with the index
//!                             preserved on the event args.
//! - `SendAddonMessage(prefix, message, channel, target)` — append to
//!                             `message_log`; queue `CHAT_MSG_ADDON` when the
//!                             message comes back to the player.
//! - `SendChatMessage(message, chatType, language, target)` — append to
//!                             `message_log` with kind `"chat"`. No event
//!                             fires — retail echoes through a different
//!                             CHAT_MSG_* channel that's already stubbed.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::{Event, EventArg};
use crate::lua_api::SimState;
use crate::lua_api::globals::font_strings_collection::set_global_val;
use crate::lua_api::globals::real::player_identity::normalized_realm_name;
use crate::lua_api::globals::unit_api::is_raid_group;
use crate::lua_api::methods::{
    borrow_state_mut, call_function_state, create_string, create_table, table_get,
};
use crate::lua_api::state::MessageLogEntry;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn opt_string(state: &mut LuaState, index: i32) -> String {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn stack_f64(state: &mut LuaState, index: i32) -> Option<f64> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n),
        _ => None,
    }
}

fn push_event_with_args(state: &mut LuaState, name: &str, args: Vec<EventArg>) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(Event {
        name: name.to_string(),
        args,
    });
    Ok(())
}

fn append_message(
    state: &mut LuaState,
    kind: &str,
    prefix: String,
    message: String,
    channel: String,
    target: String,
) -> LuaResult<()> {
    borrow_state_mut(state)?.message_log.push(MessageLogEntry {
        kind: kind.to_string(),
        prefix,
        message,
        channel,
        target,
    });
    Ok(())
}

fn append_chat_frame_message(state: &mut LuaState, text: String) -> LuaResult<()> {
    let chat_frame = table_get(state, Val::Table(state.global), "ChatFrame1");
    let add_message = table_get(state, chat_frame, "AddMessage");
    let Val::Function(_) = add_message else {
        return Ok(());
    };
    let Ok(sim) = borrow_state_mut(state) else {
        return Ok(());
    };
    let message_text = format!("{}{}", timestamp_prefix(&sim), text);
    drop(sim);

    let message_val = create_string(state, &message_text);
    let white = Val::Num(1.0);
    let _ = call_function_state(
        state,
        add_message,
        &[chat_frame, message_val, white, white, white],
    )?;
    Ok(())
}

fn timestamp_prefix(sim: &SimState) -> String {
    let Some(fmt) = sim.cvars.get("showTimestamps") else {
        return String::new();
    };
    if fmt.is_empty() || fmt == "none" {
        return String::new();
    }
    let elapsed = sim.clock_elapsed().as_secs();
    let hours = (elapsed / 3600) % 24;
    let minutes = (elapsed / 60) % 60;
    format!("{hours:02}:{minutes:02} ")
}

/// `CancelAuction(index)` — fire `AUCTION_CANCELED` carrying the index.
fn cancel_auction(state: &mut LuaState) -> LuaResult<u32> {
    let args = match stack_f64(state, 1) {
        Some(n) => vec![EventArg::Number(n)],
        None => Vec::new(),
    };
    push_event_with_args(state, "AUCTION_CANCELED", args)?;
    Ok(0)
}

/// `SendAddonMessage(prefix, message, channel, target)` — log it, and queue the
/// `CHAT_MSG_ADDON` that the server returns to the sender.
fn send_addon_message(state: &mut LuaState) -> LuaResult<u32> {
    let prefix = opt_string(state, 1);
    let message = opt_string(state, 2);
    let channel = opt_string(state, 3);
    let target = opt_string(state, 4);
    append_message(
        state,
        "addon",
        prefix.clone(),
        message.clone(),
        channel.clone(),
        target.clone(),
    )?;
    let channel = if channel.is_empty() {
        "PARTY"
    } else {
        &channel
    };
    let mut sim = borrow_state_mut(state)?;
    queue_returned_addon_message(
        &mut sim,
        "CHAT_MSG_ADDON",
        prefix,
        message,
        channel,
        &target,
    );
    Ok(0)
}

/// Queue the event for an accepted message that the server returns to the sender.
pub(crate) fn queue_returned_addon_message(
    sim: &mut SimState,
    event: &str,
    prefix: String,
    message: String,
    channel: &str,
    target: &str,
) {
    if addon_message_returns(sim, &prefix, channel, target) {
        let args = addon_message_args(sim, prefix, message, channel);
        sim.events.push(Event {
            name: event.to_string(),
            args,
        });
    }
}

/// INFERRED routing: the player hears their own group, guild and self-whisper
/// messages. From 4.1 on, only registered prefixes are delivered.
fn addon_message_returns(sim: &SimState, prefix: &str, channel: &str, target: &str) -> bool {
    if ACTIVE != ClientProfile::Wrath
        && !sim.addon_message_prefixes.is_registered(prefix.as_bytes())
    {
        return false;
    }
    match channel {
        "PARTY" => sim.party_group_active,
        "RAID" => is_raid_group(sim),
        "GUILD" => sim.world.guild_name.is_some(),
        "WHISPER" => target == sim.player.name || target == player_full_name(sim),
        _ => false,
    }
}

/// INFERRED: 3.3.5a gives no realm for a player of the same realm.
fn player_full_name(sim: &SimState) -> String {
    if ACTIVE == ClientProfile::Wrath {
        sim.player.name.clone()
    } else {
        format!("{}-{}", sim.player.name, normalized_realm_name(sim))
    }
}

/// `prefix, text, channel, sender`, then on every client with API documentation
/// `target, zoneChannelID, localID, name, instanceID`.
fn addon_message_args(
    sim: &SimState,
    prefix: String,
    message: String,
    channel: &str,
) -> Vec<EventArg> {
    let sender = player_full_name(sim);
    let mut args = vec![
        EventArg::String(prefix),
        EventArg::String(message),
        EventArg::String(channel.to_string()),
        EventArg::String(sender.clone()),
    ];
    if ACTIVE != ClientProfile::Wrath {
        // INFERRED: only a whisper names a target, and it equals the sender here.
        let target = if channel == "WHISPER" {
            sender
        } else {
            String::new()
        };
        args.extend([
            EventArg::String(target),
            EventArg::Number(0.0),
            EventArg::Number(0.0),
            EventArg::String(String::new()),
            EventArg::Number(0.0),
        ]);
    }
    args
}

/// `SendChatMessage(message, chatType, language, target)` — record the message.
/// AFK also changes the local player's status.
fn send_chat_message(state: &mut LuaState) -> LuaResult<u32> {
    let message = opt_string(state, 1);
    let chat_type = opt_string(state, 2);
    // arg 3 = language (string, ignored), arg 4 = target.
    let target = opt_string(state, 4);
    if chat_type == "AFK" {
        toggle_afk(state, &message)?;
    }
    let whisper_to = whisper_echo_target(&chat_type, &target);
    append_message(
        state,
        "chat",
        String::new(),
        message.clone(),
        chat_type,
        target,
    )?;
    match whisper_to {
        _ if message.is_empty() => {}
        Some(target) => publish_whisper_inform(state, &message, &target)?,
        None => append_chat_frame_message(state, message)?,
    }
    Ok(0)
}

/// Wrath shows a sent whisper through the server's echo, "To [name]: text".
fn whisper_echo_target(chat_type: &str, target: &str) -> Option<String> {
    let echoes = cfg!(feature = "client-wrath") && chat_type == "WHISPER";
    (echoes && !target.is_empty()).then(|| target.to_owned())
}

fn publish_whisper_inform(state: &mut LuaState, message: &str, target: &str) -> LuaResult<()> {
    let mut payload = super::channel_verbs::local_chat_payload(state);
    payload[0] = create_string(state, message);
    payload[1] = create_string(state, target);
    super::state_backed_queries::dispatch_event_now(state, "CHAT_MSG_WHISPER_INFORM", &payload)
}

fn toggle_afk(state: &mut LuaState, message: &str) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let status = &mut sim.player.afk_message;
    *status = status.is_none().then(|| message.to_owned());
    drop(sim);
    let unit = create_string(state, "player");
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_FLAGS_CHANGED", &[unit])?;
    Ok(())
}

// INFERRED local roll response using the VM's uniform integer generator.
fn random_roll(state: &mut LuaState) -> LuaResult<u32> {
    let min = roll_bound(state, 1)?;
    let max = roll_bound(state, 2)?;
    if min > max {
        return Ok(0);
    }
    let math = table_get(state, Val::Table(state.global), "math");
    let random = table_get(state, math, "random");
    let result = call_function_state(state, random, &[Val::Num(min.into()), Val::Num(max.into())])?;
    let name = crate::lua_api::methods::borrow_state(state)?
        .player
        .name
        .clone();
    let name_val = create_string(state, &name);
    let formatter = table_get(state, Val::Table(state.global), "format");
    let template = table_get(state, Val::Table(state.global), "RANDOM_ROLL_RESULT");
    let message = call_function_state(
        state,
        formatter,
        &[
            template,
            name_val,
            result,
            Val::Num(min.into()),
            Val::Num(max.into()),
        ],
    )?;
    super::channel_verbs::publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")?;
    Ok(0)
}

fn roll_bound(state: &mut LuaState, index: i32) -> LuaResult<i32> {
    let value = match stack_val(state, index) {
        Val::Num(n) if n.fract() == 0.0 && n >= 0.0 && n <= i32::MAX as f64 => Some(n as i32),
        Val::Str(_) => opt_string(state, index)
            .parse::<i32>()
            .ok()
            .filter(|n| *n >= 0),
        _ => None,
    };
    value.ok_or_else(|| rilua::runtime_error("RandomRoll: invalid bound"))
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        LuaApiMut::register_function(lua, "RandomRoll", random_roll)?;
    }
    LuaApiMut::register_function(lua, "CancelAuction", cancel_auction)?;
    LuaApiMut::register_function(lua, "SendAddonMessage", send_addon_message)?;
    LuaApiMut::register_function(lua, "SendChatMessage", send_chat_message)?;
    LuaApiMut::register_function(lua, "__wow_send_chat_message", send_chat_message)?;
    {
        let state = lua.state_mut();
        let chat_info = match table_get(state, Val::Table(state.global), "C_ChatInfo") {
            Val::Table(table_ref) => Val::Table(table_ref),
            _ => {
                let namespace = create_table(state);
                set_global_val(state, "C_ChatInfo", namespace);
                namespace
            }
        };
        if let Val::Table(chat_info_ref) = chat_info {
            table_set_rust_fn_static(state, chat_info_ref, "SendChatMessage", send_chat_message)?;
        }
    }
    Ok(())
}
