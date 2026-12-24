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
//! - `JoinPermanentChannel(name, password?, frameID?, hasVoice?)` — Forever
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

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
#[cfg(local_channel_api)]
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::ChatChannel;
#[cfg(local_channel_api)]
use crate::lua_api::state::ChatWindow;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

const CHANNEL_TYPE_ZONE: f64 = 1.0;
const CHANNEL_TYPE_CUSTOM: f64 = 3.0;

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn channel_identifier(state: &mut LuaState, index: i32) -> Option<String> {
    match stack_val(state, index) {
        Val::Num(n) => Some((n as i32).to_string()),
        _ => required_string(state, index),
    }
}

fn ensure_channel<'a>(
    channels: &'a mut Vec<ChatChannel>,
    name: &str,
) -> Option<&'a mut ChatChannel> {
    channels.iter_mut().find(|c| c.name == name)
}

fn channel_index(channels: &[ChatChannel], name: &str) -> Option<usize> {
    channels.iter().position(|c| c.name == name)
}

fn channel_type(channel_name: &str) -> f64 {
    match channel_name {
        "General" | "Trade" | "LocalDefense" | "LookingForGroup" => CHANNEL_TYPE_ZONE,
        _ => CHANNEL_TYPE_CUSTOM,
    }
}

fn ensure_namespace(state: &mut LuaState, name: &'static str) -> GcRef<Table> {
    let key_ref = state.gc.intern_string_static(name.as_bytes());
    let current = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    if let Val::Table(table_ref) = current {
        return table_ref;
    }

    let table_ref = state.gc.alloc_table(Table::new());
    if let Some(globals) = state.gc.tables.get_mut(state.global) {
        let _ = globals.raw_set(
            Val::Str(key_ref),
            Val::Table(table_ref),
            &state.gc.string_arena,
        );
    }
    state.gc.barrier_back(state.global);
    table_ref
}

fn find_channel(channels: &[ChatChannel], identifier: &str) -> Option<(usize, ChatChannel)> {
    if let Ok(local_id) = identifier.parse::<usize>()
        && local_id > 0
    {
        return channels.get(local_id - 1).cloned().map(|ch| (local_id, ch));
    }

    find_channel_by_name(channels, identifier)
}

fn find_channel_by_name(channels: &[ChatChannel], name: &str) -> Option<(usize, ChatChannel)> {
    channels
        .iter()
        .position(|channel| {
            channel.name.eq_ignore_ascii_case(name)
                || channel
                    .name_aliases
                    .iter()
                    .any(|alias| alias.eq_ignore_ascii_case(name))
        })
        .map(|index| (index + 1, channels[index].clone()))
}

fn build_channel_info(state: &mut LuaState, local_id: usize, channel: &ChatChannel) -> Val {
    let info = create_table(state);
    let name = create_string(state, &channel.name);
    let shortcut = create_string(state, &local_id.to_string());
    table_set(state, info, "name", name);
    table_set(state, info, "shortcut", shortcut);
    table_set(state, info, "localID", Val::Num(local_id as f64));
    table_set(state, info, "instanceID", Val::Num(0.0));
    table_set(state, info, "zoneChannelID", Val::Num(local_id as f64));
    table_set(
        state,
        info,
        "channelType",
        Val::Num(channel_type(&channel.name)),
    );
    info
}

/// `JoinChannelByName(name)` — append a new channel when missing.
fn join_channel_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    #[cfg(feature = "retail-12-1-5")]
    join_and_route_channel(state, &name, None)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    {
        let mut st = borrow_state_mut(state)?;
        if channel_index(&st.chat_channels, &name).is_none() {
            st.chat_channels.push(ChatChannel {
                name,
                ..ChatChannel::default()
            });
        }
    }
    Ok(0)
}

/// The selected Forever SlashCommands.lua and ChannelFrame.lua consume a
/// truthy channel kind plus optional canonical name. The kind agrees with the
/// existing PermanentChatChannelType-backed channel metadata query.
///
/// This local server model accepts the join immediately. Password authentication,
/// voice transport, and rejoining across simulator sessions are not modeled.
#[cfg(local_channel_api)]
pub(crate) fn join_permanent_channel(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    let frame_id = stack_i32(state, 3).filter(|id| (1..=10).contains(id));
    let (local_id, joined) = join_and_route_channel(state, &name, frame_id)?;
    // Commit membership/routing before callbacks query GetChannelName. Event
    // timing/order is an inferred local policy, not a native server recording.
    if joined {
        notify_channel_notice(
            state,
            "CHAT_MSG_CHANNEL_NOTICE",
            "YOU_JOINED",
            local_id,
            &name,
            "",
        );
        fire_named_event_state(state, "CHANNEL_UI_UPDATE", &[]);
    }
    let canonical_name = create_string(state, &name);
    state.push(Val::Num(channel_type(&name)));
    state.push(canonical_name);
    Ok(2)
}

#[cfg(local_channel_api)]
fn join_and_route_channel(
    state: &LuaState,
    name: &str,
    frame: Option<i32>,
) -> LuaResult<(usize, bool)> {
    let mut sim = borrow_state_mut(state)?;
    let existing = channel_index(&sim.chat_channels, name);
    let index = existing.unwrap_or(sim.chat_channels.len());
    #[cfg(feature = "retail-12-1-5")]
    sim.pending_chat_channel_invites.remove(name);
    if existing.is_none() {
        let owner = (channel_type(name) == CHANNEL_TYPE_CUSTOM).then(|| sim.player.name.clone());
        sim.chat_channels.push(ChatChannel {
            name: name.into(),
            owner,
            announcements: true,
            ..ChatChannel::default()
        });
    }
    if let Some(frame) = frame {
        let window = sim
            .chat_windows
            .entry(frame)
            .or_insert_with(|| ChatWindow::for_index(frame));
        if window.channel_names.insert(name.into()) {
            window.channels.push(name.into());
        }
    }
    Ok((index + 1, existing.is_none()))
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

#[cfg(local_channel_api)]
pub(crate) fn notify_channel_notice(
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
    let display = create_string(state, &format!("{local_id}. {name}"));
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

pub(crate) fn zone_channel_id(name: &str, local_id: usize) -> f64 {
    if channel_type(name) == CHANNEL_TYPE_ZONE {
        local_id as f64
    } else {
        0.0
    }
}

pub(crate) fn publish_chat_list_message(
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
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
pub(crate) fn publish_system_line(
    state: &mut LuaState,
    key: &str,
    name: Option<&str>,
) -> LuaResult<()> {
    use crate::lua_api::methods::{call_function_state, table_get};
    let globals = Val::Table(state.global);
    let mut message = table_get(state, globals, key);
    if let Some(name) = name {
        let format = table_get(state, globals, "format");
        let name = create_string(state, name);
        message = call_function_state(state, format, &[message, name])?;
    }
    publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")
}

pub(crate) fn local_chat_payload(state: &mut LuaState) -> [Val; 18] {
    let empty = create_string(state, "");
    let mut payload = [empty; 18];
    for index in [6, 7, 9, 10, 12] {
        payload[index] = Val::Num(0.0);
    }
    payload[13..17].fill(Val::Bool(false));
    payload[17] = empty_discord_notice(state, empty);
    payload
}

// INFERRED: joined channel listings are local snapshot responses.
fn list_channels(state: &mut LuaState) -> LuaResult<u32> {
    let lines: Vec<_> = borrow_state(state)?
        .chat_channels
        .iter()
        .enumerate()
        .map(|(index, row)| format!("{}. {}", index + 1, row.name))
        .collect();
    let message = create_string(state, &lines.join(", "));
    publish_chat_list_message(state, "CHAT_MSG_CHANNEL_LIST", message, 0, "")?;
    Ok(0)
}

// VERIFIED (R88h174): the named form accepts a string or a number as text.
// INFERRED: publish the simulator's local response, not a synchronous Lua return value.
fn list_channel_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = match stack_val(state, 1) {
        Val::Num(number) => number.to_string(),
        Val::Str(_) => String::from_stack(state, 1)?,
        _ => return Err(rilua::runtime_error("Usage: ListChannelByName(channel)")),
    };
    let (found, player) = {
        let sim = borrow_state(state)?;
        (
            find_channel(&sim.chat_channels, &name),
            sim.player.name.clone(),
        )
    };
    if let Some((index, channel)) = found {
        let mut members: Vec<_> = channel.members.into_iter().collect();
        members.sort();
        members.retain(|member| member != &player);
        members.insert(0, player);
        let message = create_string(state, &members.join(", "));
        publish_chat_list_message(
            state,
            "CHAT_MSG_CHANNEL_LIST",
            message,
            index,
            &channel.name,
        )?;
    }
    Ok(0)
}

fn get_channel_list(state: &mut LuaState) -> LuaResult<u32> {
    let channels = borrow_state(state)?.chat_channels.clone();
    let value_count = channels.len() * 3;
    state.ensure_stack(state.top + value_count);
    for (index, channel) in channels.iter().enumerate() {
        let channel_id = index + 1;
        let name = create_string(state, &channel.name);
        state.push(Val::Num(channel_id as f64));
        state.push(name);
        state.push(Val::Bool(channel.joined_state == 1));
    }
    Ok(value_count as u32)
}

fn get_channel_name(state: &mut LuaState) -> LuaResult<u32> {
    let identifier = stack_val(state, 1);
    let channels = borrow_state(state)?.chat_channels.clone();
    let found = match identifier {
        Val::Num(number) => (number as usize).checked_sub(1).and_then(|index| {
            channels
                .get(index)
                .cloned()
                .map(|channel| (index + 1, channel))
        }),
        _ => required_string(state, 1).and_then(|name| find_channel(&channels, &name)),
    };
    match found {
        Some((local_id, channel)) => {
            let name = create_string(state, &channel.name);
            state.push(Val::Num(local_id as f64));
            state.push(name);
        }
        None => {
            state.push(Val::Num(0.0));
            state.push(Val::Nil);
        }
    }
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    Ok(4)
}

fn enumerate_server_channels(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_channel_info_from_identifier(state: &mut LuaState) -> LuaResult<u32> {
    let Some(identifier) = channel_identifier(state, 1) else {
        return Ok(0);
    };
    let channels = borrow_state(state)?.chat_channels.clone();
    if let Some((local_id, channel)) = find_channel(&channels, &identifier) {
        let info = build_channel_info(state, local_id, &channel);
        state.push(info);
        return Ok(1);
    }
    Ok(0)
}

fn get_num_active_channels(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.chat_channels.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_channel_shortcut(state: &mut LuaState) -> LuaResult<u32> {
    let channel_id = stack_i32(state, 1).unwrap_or(0);
    let shortcut = create_string(state, &channel_id.to_string());
    state.push(shortcut);
    Ok(1)
}

fn get_general_channel_local_id(state: &mut LuaState) -> LuaResult<u32> {
    let channels = borrow_state(state)?.chat_channels.clone();
    let local_id = channel_index(&channels, "General")
        .map(|index| Val::Num(index as f64 + 1.0))
        .unwrap_or(Val::Nil);
    state.push(local_id);
    Ok(1)
}

fn is_channel_regional(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_regional_service_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// `JoinTemporaryChannel(name)` — alias. Retail expires these on logout;
/// sim does not model session boundaries so the entry is permanent.
fn join_temporary_channel(state: &mut LuaState) -> LuaResult<u32> {
    join_channel_by_name(state)
}

/// `ChannelLeave(name)` — drop channel by name. Silent no-op when absent.
fn channel_leave(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    borrow_state_mut(state)?
        .chat_channels
        .retain(|c| c.name != name);
    Ok(0)
}

fn mutate_channel_player(
    state: &mut LuaState,
    mutate: impl FnOnce(&mut ChatChannel, &str),
) -> LuaResult<u32> {
    let (Some(channel), Some(player)) = (required_string(state, 1), required_string(state, 2))
    else {
        return Ok(0);
    };
    let mut st = borrow_state_mut(state)?;
    if let Some(ch) = ensure_channel(&mut st.chat_channels, &channel) {
        mutate(ch, &player);
    }
    Ok(0)
}

/// `ChannelBan(name, player)` — ban a player from a channel, also
/// evicting them if currently a member.
fn channel_ban(state: &mut LuaState) -> LuaResult<u32> {
    mutate_channel_player(state, |ch, player| {
        ch.banned.insert(player.to_string());
        ch.members.remove(player);
        ch.moderators.remove(player);
    })
}

/// `ChannelInvite(name, player)` — add member; idempotent via BTreeSet.
fn channel_invite(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(channel), Some(player)) = (required_string(state, 1), required_string(state, 2))
    else {
        return Ok(0);
    };
    let mut st = borrow_state_mut(state)?;
    if let Some(ch) = ensure_channel(&mut st.chat_channels, &channel)
        && !ch.banned.contains(&player)
    {
        ch.members.insert(player);
    }
    Ok(0)
}

/// `ChannelKick(name, player)` — remove from members (no ban record).
fn channel_kick(state: &mut LuaState) -> LuaResult<u32> {
    mutate_channel_player(state, |ch, player| {
        ch.members.remove(player);
        ch.moderators.remove(player);
    })
}

/// `ChannelModerator(name, player)` — grant moderator; player must be a
/// current member.
fn channel_moderator(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(channel), Some(player)) = (required_string(state, 1), required_string(state, 2))
    else {
        return Ok(0);
    };
    let mut st = borrow_state_mut(state)?;
    if let Some(ch) = ensure_channel(&mut st.chat_channels, &channel)
        && ch.members.contains(&player)
    {
        ch.moderators.insert(player);
    }
    Ok(0)
}

/// `ChannelUnmoderator(name, player)` — revoke moderator.
fn channel_unmoderator(state: &mut LuaState) -> LuaResult<u32> {
    mutate_channel_player(state, |ch, player| {
        ch.moderators.remove(player);
    })
}

/// `SwapChatChannelLinks(a, b)` — swap channels at positions a and b
/// (1-based). Silent no-op for out-of-range indices.
fn swap_chat_channel_links(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(a), Some(b)) = (stack_i32(state, 1), stack_i32(state, 2)) else {
        return Ok(0);
    };
    let Some(a0) = a.checked_sub(1).and_then(|n| usize::try_from(n).ok()) else {
        return Ok(0);
    };
    let Some(b0) = b.checked_sub(1).and_then(|n| usize::try_from(n).ok()) else {
        return Ok(0);
    };
    let mut st = borrow_state_mut(state)?;
    let len = st.chat_channels.len();
    if a0 < len && b0 < len {
        st.chat_channels.swap(a0, b0);
    }
    Ok(0)
}

#[cfg(local_channel_api)]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder.set_function("SetChatChannelGroup", set_chat_channel_group)?;
    #[cfg(feature = "retail-12-1-5")]
    let builder = super::real::channel_invites::register_admin(builder)?;
    super::real::display_channels::register_admin(builder)
}

#[cfg(local_channel_api)]
fn set_chat_channel_group(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let kind = Option::<i32>::from_stack(state, 2)?;
    // ChatConstantsDocumentation.lua:40–54: PrivateParty/PublicParty.
    if kind.is_some_and(|kind| !matches!(kind, 2 | 3)) {
        return Err(rilua::runtime_error(
            "expected a party ChatChannelType or nil",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    let row = ensure_channel(&mut sim.chat_channels, &name)
        .ok_or_else(|| rilua::runtime_error("unknown joined channel"))?;
    row.display_group_type = kind;
    Ok(0)
}

#[cfg(local_channel_api)]
fn register_display_channel_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use super::real::display_channels as display;
    LuaApiMut::register_function(
        lua,
        "GetNumDisplayChannels",
        display::get_num_display_channels,
    )?;
    LuaApiMut::register_function(lua, "GetNumGroupChannels", display::get_num_group_channels)?;
    LuaApiMut::register_function(
        lua,
        "GetChannelDisplayInfo",
        display::get_channel_display_info,
    )?;
    display::register_all(lua)?;
    Ok(())
}

fn register_channel_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetChannelList", get_channel_list)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Wrath
    ) {
        // VERIFIED (R88h174): Retail and Forever register these globals; Wrath
        // ChatFrame.lua calls them.
        LuaApiMut::register_function(lua, "ListChannels", list_channels)?;
        LuaApiMut::register_function(lua, "ListChannelByName", list_channel_by_name)?;
    }
    LuaApiMut::register_function(lua, "GetChannelName", get_channel_name)?;
    LuaApiMut::register_function(lua, "EnumerateServerChannels", enumerate_server_channels)?;
    LuaApiMut::register_function(lua, "JoinChannelByName", join_channel_by_name)?;
    LuaApiMut::register_function(lua, "JoinTemporaryChannel", join_temporary_channel)?;
    LuaApiMut::register_function(lua, "ChannelLeave", channel_leave)?;
    LuaApiMut::register_function(lua, "ChannelBan", channel_ban)?;
    LuaApiMut::register_function(lua, "ChannelInvite", channel_invite)?;
    LuaApiMut::register_function(lua, "ChannelKick", channel_kick)?;
    LuaApiMut::register_function(lua, "ChannelModerator", channel_moderator)?;
    LuaApiMut::register_function(lua, "ChannelUnmoderator", channel_unmoderator)?;
    LuaApiMut::register_function(lua, "SwapChatChannelLinks", swap_chat_channel_links)?;
    #[cfg(local_channel_api)]
    register_display_channel_queries(lua)?;
    Ok(())
}

fn register_chat_info_namespace(state: &mut LuaState) -> LuaResult<()> {
    let chat_info = ensure_namespace(state, "C_ChatInfo");
    register_chat_info_lookup_functions(state, chat_info)?;
    register_chat_info_regional_functions(state, chat_info)
}

fn register_chat_info_lookup_functions(
    state: &mut LuaState,
    chat_info: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        chat_info,
        "GetChannelInfoFromIdentifier",
        get_channel_info_from_identifier,
    )?;
    table_set_rust_fn_static(
        state,
        chat_info,
        "GetNumActiveChannels",
        get_num_active_channels,
    )?;
    table_set_rust_fn_static(state, chat_info, "GetChannelShortcut", get_channel_shortcut)?;
    table_set_rust_fn_static(
        state,
        chat_info,
        "GetGeneralChannelLocalID",
        get_general_channel_local_id,
    )?;
    register_general_channel_id(state, chat_info)
}

fn register_general_channel_id(state: &mut LuaState, chat_info: GcRef<Table>) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let query = crate::c_api::chat_channel_observations::general_channel_id;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let query = get_general_channel_local_id;
    table_set_rust_fn_static(state, chat_info, "GetGeneralChannelID", query)
}

fn register_chat_info_regional_functions(
    state: &mut LuaState,
    chat_info: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, chat_info, "IsChannelRegional", is_channel_regional)?;
    table_set_rust_fn_static(
        state,
        chat_info,
        "IsChannelRegionalForChannelID",
        is_channel_regional,
    )?;
    table_set_rust_fn_static(
        state,
        chat_info,
        "IsRegionalServiceAvailable",
        is_regional_service_available,
    )
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_channel_globals(lua)?;
    #[cfg(feature = "retail-12-1-5")]
    super::real::channel_invites::register(lua)?;
    let state = lua.state_mut();
    register_chat_info_namespace(state)?;
    Ok(())
}
