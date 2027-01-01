//! SimState-backed chat channel globals and channel metadata probes.
//!
//! Round-trips the player's joined chat channels through the global channel
//! verb family and `C_ChatInfo` (TTS preferences live in `c_api`):
//!
//! - `GetChannelList()` — returns `(id, name, disabled)` triples.
//! - `GetChannelName(channel)` — resolves local channel IDs / names.
//! - `EnumerateServerChannels()` — returns server-managed channel names.
//! - `JoinChannelByName(name)`   — append new channel if missing.
//! - `JoinTemporaryChannel(name)` — alias of `JoinChannelByName`; retail
//!                                   auto-removes these on logout. Not
//!                                   modelled here.
//! - `JoinPermanentChannel(name, password?, frameID?, hasVoice?)` —
//!   local-session membership, chat-window routing, and join notifications.
//! - `ChannelLeave(name)`        — remove channel by name.
//! - `ChannelBan(name, player)`  — add player to channel's banned set,
//!                                   remove from members.
//! - `ChannelInvite(name, p)`    — add player to members (idempotent).
//! - `ChannelKick(name, p)`      — remove from members (no ban).
//! - `ChannelModerator(n, p)`    — add to moderators (player must be in
//!                                   channel first; silent no-op otherwise).
//! - `ChannelUnmoderator(n, p)`  — remove from moderators.
//! - `SwapChatChannelLinks(a, b)` — swap channels at positions a and b.
//! - `C_ChatInfo.GetChannelInfoFromIdentifier(idOrName)` — returns metadata.
//!
//! Channel-number semantics mirror retail: slot 1 = channel #1.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

const CHANNEL_TYPE_ZONE: f64 = 1.0;
pub const CHANNEL_TYPE_CUSTOM: f64 = 3.0;

pub fn channel_type(channel_name: &str) -> f64 {
    match channel_name {
        "General" | "Trade" | "LocalDefense" | "LookingForGroup" => CHANNEL_TYPE_ZONE,
        _ => CHANNEL_TYPE_CUSTOM,
    }
}

fn empty_discord_notice(state: &mut LuaState, empty: Val) -> Val {
    let discord = create_table(state);
    for field in [
        "globalName",
        "lastOnlineGUID",
        "lastOnlineName",
        "forwardedMessage",
    ] {
        table_set(state, discord, field, empty);
    }
    // ChatFrameUtil.GetDecoratedSenderName treats zero as no Discord sender.
    table_set(state, discord, "userID", Val::Num(0.0));
    table_set(state, discord, "type", Val::Num(0.0));
    for field in [
        "hasAttachment",
        "hasPoll",
        "hasEmbed",
        "hasSticker",
        "hasEmoji",
        "hasError",
        "hasForwardedMessage",
        "fromDiscord",
    ] {
        table_set(state, discord, field, Val::Bool(false));
    }
    discord
}

pub fn notify_channel_notice(
    state: &mut LuaState,
    event: &str,
    reason: &str,
    local_id: usize,
    name: &str,
    player: &str,
) {
    // Pinned Retail and Forever ChatInfoDocumentation: 18 positional fields.
    let reason = create_string(state, reason);
    let player = create_string(state, player);
    let empty = create_string(state, "");
    // The player is not in a channel without a local number.
    let display = match local_id {
        0 => create_string(state, name),
        _ => create_string(state, &format!("{local_id}. {name}")),
    };
    let base_name = create_string(state, name);
    let discord = empty_discord_notice(state, empty);
    let zone_id = zone_channel_id(name, local_id);
    let mut payload = [empty; 18];
    payload[0] = reason;
    payload[1] = player;
    payload[3] = display;
    payload[6] = Val::Num(zone_id);
    payload[7] = Val::Num(local_id as f64);
    payload[8] = base_name;
    for index in [9, 10, 12] {
        payload[index] = Val::Num(0.0);
    }
    payload[13..17].fill(Val::Bool(false));
    payload[17] = discord;
    fire_named_event_state(state, event, &payload);
}

pub fn zone_channel_id(name: &str, local_id: usize) -> f64 {
    if channel_type(name) == CHANNEL_TYPE_ZONE {
        local_id as f64
    } else {
        0.0
    }
}

pub fn publish_chat_list_message(
    state: &mut LuaState,
    event: &str,
    message: Val,
    local_id: usize,
    name: &str,
) -> LuaResult<()> {
    let mut payload = local_chat_payload(state);
    payload[0] = message;
    payload[3] = create_string(state, name);
    payload[8] = payload[3];
    payload[6] = Val::Num(zone_channel_id(name, local_id));
    payload[7] = Val::Num(local_id as f64);
    super::state_backed_queries::dispatch_event_now(state, event, &payload)
}

/// Prints a `GlobalStrings` line as a system message; `name` fills its placeholder.
pub fn publish_system_line(state: &mut LuaState, key: &str, name: Option<&str>) -> LuaResult<()> {
    let arguments = name.map(|name| create_string(state, name));
    publish_formatted_line(state, "CHAT_MSG_SYSTEM", key, arguments.as_slice())
}

/// Prints a `GlobalStrings` line as the chat message `event`; `arguments` fill its placeholders.
pub fn publish_formatted_line(
    state: &mut LuaState,
    event: &str,
    key: &str,
    arguments: &[Val],
) -> LuaResult<()> {
    use crate::lua_api::methods::{call_function_state, table_get};
    let globals = Val::Table(state.global);
    let mut message = table_get(state, globals, key);
    if !arguments.is_empty() {
        let format = table_get(state, globals, "format");
        message = call_function_state(state, format, &[&[message][..], arguments].concat())?;
    }
    publish_chat_list_message(state, event, message, 0, "")
}

pub fn local_chat_payload(state: &mut LuaState) -> [Val; 18] {
    let empty = create_string(state, "");
    let mut payload = [empty; 18];
    for index in [6, 7, 9, 10, 12] {
        payload[index] = Val::Num(0.0);
    }
    payload[13..17].fill(Val::Bool(false));
    payload[17] = empty_discord_notice(state, empty);
    payload
}
