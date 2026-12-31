//! Local chat channel ownership, membership and selection over the joined-channel model.
use crate::lua_api::globals::channel_verbs::{join_permanent_channel, notify_channel_notice};
#[cfg(feature = "client-wrath")]
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{ChatChannel, SimState};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

mod rows;
pub(crate) use rows::{
    ChatDisplayHeader, display_channel_at, get_channel_display_info, get_num_display_channels,
    get_num_group_channels, register_admin,
};

const QUERIES: &[(&str, RustFn)] = &[
    ("JoinPermanentChannel", join_permanent_channel),
    ("LeaveChannelByName", leave_by_name),
    ("LeaveChannelByLocalID", leave_by_id),
    ("GetNumChannelMembers", member_count),
    ("GetSelectedDisplayChannel", selected_channel_id),
    ("SetSelectedDisplayChannel", select_channel),
    ("IsDisplayChannelModerator", is_moderator),
    ("IsDisplayChannelOwner", is_owner),
    #[cfg(classic_client_api)]
    ("IsChannelModerator", moderates_named),
    #[cfg(classic_client_api)]
    ("IsChannelOwner", owns_named),
    ("SetChannelOwner", set_owner),
    ("DisplayChannelOwner", display_channel_owner),
    ("ChannelUnban", unban),
    ("SetChannelPassword", set_password),
    ("ChannelToggleAnnouncements", toggle_announcements),
    #[cfg(feature = "client-wrath")]
    ("GetChannelRosterInfo", roster_info),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

fn channel_index(sim: &SimState, name: &str) -> Option<usize> {
    sim.chat_channels
        .iter()
        .position(|channel| channel.name.eq_ignore_ascii_case(name))
}

fn selected_index(sim: &SimState) -> Option<usize> {
    rows::display_index_for_name(sim, sim.selected_display_channel.as_deref()?)
}

fn selected_channel(sim: &SimState) -> Option<&ChatChannel> {
    sim.chat_channels.get(channel_index(
        sim,
        sim.selected_display_channel.as_deref()?,
    )?)
}

fn select_channel(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.selected_display_channel = id
        .checked_sub(1)
        .and_then(|index| display_channel_at(&sim, index as usize))
        .map(|channel| channel.name.clone());
    let count = selected_channel(&sim).map(|channel| channel.members.len() + 1);
    drop(sim);
    if let Some(count) = count {
        let args = [Val::Num(f64::from(id)), Val::Num(count as f64)];
        fire_named_event_state(state, "CHANNEL_ROSTER_UPDATE", &args);
    }
    Ok(0)
}

fn selected_channel_id(state: &mut LuaState) -> LuaResult<u32> {
    let index = selected_index(&*borrow_state(state)?);
    state.push(index.map_or(Val::Nil, |index| Val::Num((index + 1) as f64)));
    Ok(1)
}

fn member_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = selected_channel(&*borrow_state(state)?).map_or(0, |channel| {
        channel
            .roster_count_override
            .unwrap_or(channel.members.len() as u64 + 1)
    });
    // R88h137: full-width presence check, then signed low-word publication.
    let result = if count == 0 {
        Val::Nil
    } else {
        Val::Num((count as i32).into())
    };
    state.push(result);
    Ok(1)
}

/// 3.3.5 roster row: name, owner, moderator, muted, voice active, voice enabled.
/// The local player is the first row. Voice is not modeled.
#[cfg(feature = "client-wrath")]
fn roster_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let row = u32::from_stack(state, 2)?;
    let member = {
        let sim = borrow_state(state)?;
        let slot = id.checked_sub(1).map(|index| index as usize);
        let channel = slot.and_then(|slot| display_channel_at(&sim, slot));
        channel.and_then(|channel| {
            let names = std::iter::once(&sim.player.name).chain(&channel.members);
            let name = names.into_iter().nth(row.checked_sub(1)? as usize)?;
            Some((name.clone(), owns(channel, name), moderates(channel, name)))
        })
    };
    let Some((name, owner, moderator)) = member else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    let flag = |set: bool| if set { Val::Num(1.0) } else { Val::Nil };
    for value in [
        name,
        flag(owner),
        flag(moderator),
        Val::Nil,
        Val::Nil,
        Val::Nil,
    ] {
        state.push(value);
    }
    Ok(6)
}

fn owns(channel: &ChatChannel, name: &str) -> bool {
    channel.owner.as_deref() == Some(name)
}

fn moderates(channel: &ChatChannel, name: &str) -> bool {
    owns(channel, name) || channel.moderators.contains(name)
}

fn is_owner(state: &mut LuaState) -> LuaResult<u32> {
    let owned = {
        let sim = borrow_state(state)?;
        selected_channel(&sim).is_some_and(|channel| owns(channel, &sim.player.name))
    };
    state.push(Val::Bool(owned));
    Ok(1)
}

/// `IsChannelOwner(name)`: the player owns the joined channel with this name (Classic ChannelList.lua).
#[cfg(classic_client_api)]
fn owns_named(state: &mut LuaState) -> LuaResult<u32> {
    push_named_right(state, owns)
}

#[cfg(classic_client_api)]
fn moderates_named(state: &mut LuaState) -> LuaResult<u32> {
    push_named_right(state, moderates)
}

#[cfg(classic_client_api)]
fn push_named_right(
    state: &mut LuaState,
    has_right: fn(&ChatChannel, &str) -> bool,
) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let right = {
        let sim = borrow_state(state)?;
        channel_index(&sim, &name)
            .is_some_and(|index| has_right(&sim.chat_channels[index], &sim.player.name))
    };
    state.push(Val::Bool(right));
    Ok(1)
}

fn is_moderator(state: &mut LuaState) -> LuaResult<u32> {
    let authorized = {
        let sim = borrow_state(state)?;
        selected_channel(&sim).is_some_and(|channel| moderates(channel, &sim.player.name))
    };
    state.push(Val::Bool(authorized));
    Ok(1)
}

fn leave_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let index = channel_index(&*borrow_state(state)?, &name);
    leave_channel(state, index)
}

fn leave_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    leave_channel(state, id.checked_sub(1).map(|index| index as usize))
}

fn remove_channel(sim: &mut SimState, index: usize) -> Option<String> {
    if index >= sim.chat_channels.len() {
        return None;
    }
    let name = sim.chat_channels.remove(index).name;
    if sim.selected_display_channel.as_deref() == Some(&name) {
        sim.selected_display_channel = None;
    }
    for window in sim.chat_windows.values_mut() {
        window.channel_names.remove(&name);
        window.channels.retain(|channel| channel != &name);
    }
    Some(name)
}

fn leave_channel(state: &mut LuaState, index: Option<usize>) -> LuaResult<u32> {
    let Some(index) = index else { return Ok(0) };
    let name = remove_channel(&mut *borrow_state_mut(state)?, index);
    let Some(name) = name else { return Ok(0) };
    notify_channel_notice(
        state,
        "CHAT_MSG_CHANNEL_NOTICE",
        "YOU_LEFT",
        index + 1,
        &name,
        "",
    );
    fire_named_event_state(state, "CHANNEL_UI_UPDATE", &[]);
    Ok(0)
}

fn display_channel_owner(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let (id, name, owner) = {
        let sim = borrow_state(state)?;
        let Some(index) = channel_index(&sim, &name) else {
            return Ok(0);
        };
        let channel = &sim.chat_channels[index];
        let Some(owner) = channel.owner.clone() else {
            return Ok(0);
        };
        (index + 1, channel.name.clone(), owner)
    };
    publish_owner_reply(state, id, &name, &owner)
}

fn publish_owner_reply(state: &mut LuaState, id: usize, name: &str, owner: &str) -> LuaResult<u32> {
    use crate::lua_api::methods::{call_function_state, create_string, table_get};
    let formatter = table_get(state, Val::Table(state.global), "format");
    let template = table_get(state, Val::Table(state.global), "CHAT_CHANNEL_OWNER_NOTICE");
    let channel = create_string(state, &format!("{id}. {name}"));
    let owner = create_string(state, owner);
    let message = call_function_state(
        state,
        formatter,
        &[template, Val::Num(id as f64), channel, owner],
    )?;
    // INFERRED local reply: independent of a chat window's channel subscriptions.
    crate::lua_api::globals::channel_verbs::publish_chat_list_message(
        state,
        "CHAT_MSG_SYSTEM",
        message,
        0,
        "",
    )?;
    Ok(0)
}

fn set_owner(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let new_owner = String::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = channel_index(&sim, &name) else {
        return Ok(0);
    };
    let player = sim.player.name.clone();
    let channel = &mut sim.chat_channels[index];
    let eligible = new_owner == player || channel.members.contains(&new_owner);
    if !owns(channel, &player) || !eligible {
        return Ok(0);
    }
    channel.owner = Some(new_owner.clone());
    let canonical_name = channel.name.clone();
    drop(sim);
    notify_channel_notice(
        state,
        "CHAT_MSG_CHANNEL_NOTICE_USER",
        "OWNER_CHANGED",
        index + 1,
        &canonical_name,
        &new_owner,
    );
    fire_named_event_state(state, "CHANNEL_UI_UPDATE", &[]);
    Ok(0)
}

fn unban(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let member = String::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = channel_index(&sim, &name) else {
        return Ok(0);
    };
    let player = sim.player.name.clone();
    let channel = &mut sim.chat_channels[index];
    if moderates(channel, &player) {
        channel.banned.remove(&member);
    }
    Ok(0)
}

fn toggle_announcements(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = channel_index(&sim, &name) else {
        return Ok(0);
    };
    let player = sim.player.name.clone();
    let channel = &mut sim.chat_channels[index];
    if !moderates(channel, &player) {
        return Ok(0);
    }
    channel.announcements = !channel.announcements;
    let reason = if channel.announcements {
        "ANNOUNCEMENTS_ON"
    } else {
        "ANNOUNCEMENTS_OFF"
    };
    let canonical_name = channel.name.clone();
    drop(sim);
    notify_channel_notice(
        state,
        "CHAT_MSG_CHANNEL_NOTICE_USER",
        reason,
        index + 1,
        &canonical_name,
        &player,
    );
    Ok(0)
}

/// The answer of the server to one `SetChannelPassword`.
#[derive(Debug)]
pub(crate) struct ChannelPasswordReply {
    local_id: usize,
    name: String,
    reason: &'static str,
}

/// VERIFIED on Mists (answer 537, part 2): a number, also at the start of a text, is a local channel;
/// no such channel sends nothing. The client does not test the rights and accepts an empty password.
/// INFERRED: the answer of the server.
fn set_password(state: &mut LuaState) -> LuaResult<u32> {
    let channel = text_argument(state, 1)?;
    text_argument(state, 2)?;
    if channel.is_empty() {
        return Ok(0);
    }
    let reply = {
        let sim = borrow_state(state)?;
        let index = match leading_channel_number(&channel) {
            0 => channel_index(&sim, &channel),
            number if number <= sim.chat_channels.len() => Some(number - 1),
            _ => return Ok(0),
        };
        password_reply(&sim, index, channel)
    };
    borrow_state_mut(state)?
        .channel_password_replies
        .push_back(reply);
    defer_rust_event(state, publish_password_reply, "SetChannelPassword")?;
    Ok(0)
}

/// VERIFIED (answer 537, part 2): the client turns a number into its text.
fn text_argument(state: &LuaState, index: i32) -> LuaResult<String> {
    let value = stack_val(state, index);
    match value {
        Val::Num(_) => Ok(value.to_string()),
        _ => val_to_string(state, value)
            .ok_or_else(|| rilua::stdlib::type_error(state, index as usize - 1, "string")),
    }
}

/// The hexadecimal number after `0x`, or the decimal number at the start of the text; otherwise 0.
fn leading_channel_number(text: &str) -> usize {
    let hexadecimal = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"));
    let (digits, radix) = hexadecimal.map_or((text, 10), |digits| (digits, 16));
    let end = digits
        .find(|digit: char| !digit.is_digit(radix))
        .unwrap_or(digits.len());
    usize::from_str_radix(&digits[..end], radix).unwrap_or(0)
}

fn password_reply(sim: &SimState, index: Option<usize>, name: String) -> ChannelPasswordReply {
    let Some(index) = index else {
        return ChannelPasswordReply {
            local_id: 0,
            name,
            reason: "NOT_MEMBER",
        };
    };
    let channel = &sim.chat_channels[index];
    let reason = if moderates(channel, &sim.player.name) {
        "PASSWORD_CHANGED"
    } else {
        "NOT_MODERATOR"
    };
    ChannelPasswordReply {
        local_id: index + 1,
        name: channel.name.clone(),
        reason,
    }
}

fn publish_password_reply(state: &mut LuaState) -> LuaResult<u32> {
    let (reply, player) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(reply) = sim.channel_password_replies.pop_front() else {
            return Ok(0);
        };
        (reply, sim.player.name.clone())
    };
    let (event, player) = if reply.reason == "PASSWORD_CHANGED" {
        ("CHAT_MSG_CHANNEL_NOTICE_USER", player.as_str())
    } else {
        ("CHAT_MSG_CHANNEL_NOTICE", "")
    };
    notify_channel_notice(
        state,
        event,
        reply.reason,
        reply.local_id,
        &reply.name,
        player,
    );
    Ok(0)
}
