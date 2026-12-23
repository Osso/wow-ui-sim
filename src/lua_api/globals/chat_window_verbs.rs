//! Chat window presentation + subscription verbs.
//!
//! Migrates chat-window entries off `GLOBAL_NIL_STUBS`:
//!
//! - `SetChatWindowAlpha(index, a)`           — alpha ∈ [0,1]
//! - `SetChatWindowSize(index, fontSize)`     — store chat font size
//! - `SetChatWindowColor(index, r, g, b)`     — RGB ∈ [0,1]
//! - `SetChatWindowLocked(index, locked?)`    — default true when arg omitted
//! - `SetChatWindowUninteractable(i, u?)`     — default true when arg omitted
//! - `AddChatWindowChannel(index, channel)`   — subscribe window to channel
//! - `RemoveChatWindowChannel(index, channel)` — unsubscribe window from channel
//! - `AddChatWindowMessages(index, group)`    — subscribe window to group
//! - `RemoveChatWindowMessages(index, group)` — unsubscribe window from group
//! - `ChangeChatColor(channel, r, g, b)`      — per-chat-type color override
//! - `SetChatColorNameByClass(group, on)`     — per-type color-name-by-class flag
//!   (Retail; fires `UPDATE_CHAT_COLOR_NAME_BY_CLASS`, WHISPER mirrors REPLY)
//! - `GetChatWindowChannels(index)`           — returns (name, zoneChannelID) pairs
//! - `GetChatWindowMessages(index)`           — returns message-group varargs
//! - `GetChatWindowInfo(index)`               — reads the modeled window record
//! - `SetChatWindowName/Shown/Docked(index, value)` — update layout state
//! - `Get/SetChatWindowSavedDimensions/Position` — store saved geometry
//!
//! Chat windows are keyed by 1-based chat-frame index (`ChatFrame1` → 1).
//! Windows are lazily created on first touch.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::ChatWindow;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) mod chat_colors;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
mod layout;

/// Initial persistent window records; additional windows remain lazy.
pub(crate) fn initial_windows() -> std::collections::HashMap<i32, ChatWindow> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    return layout::default_windows();
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    )))]
    std::collections::HashMap::new()
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_f32(state: &mut LuaState, index: i32) -> Option<f32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as f32),
        _ => None,
    }
}

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

fn stack_truthy(state: &mut LuaState, index: i32, default: bool) -> bool {
    match stack_val(state, index) {
        Val::Nil => default,
        Val::Bool(b) => b,
        Val::Num(n) => n != 0.0,
        _ => true,
    }
}

fn window_entry<'a>(
    state: &'a mut LuaState,
    index: i32,
) -> LuaResult<std::cell::RefMut<'a, crate::lua_api::SimState>> {
    let mut st = borrow_state_mut(state)?;
    st.chat_windows
        .entry(index)
        .or_insert_with(|| ChatWindow::for_index(index));
    Ok(st)
}

/// `SetChatWindowAlpha(index, alpha)` — alpha clamped to [0, 1].
fn set_chat_window_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let alpha = stack_f32(state, 2).unwrap_or(1.0).clamp(0.0, 1.0);
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.alpha = alpha;
    }
    Ok(0)
}

/// `SetChatWindowSize(index, fontSize)` — store the chat frame font size.
fn set_chat_window_size(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let font_size = stack_f32(state, 2).unwrap_or(12.0).max(1.0);
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.font_size = font_size;
    }
    Ok(0)
}

/// `SetChatWindowColor(index, r, g, b)` — channel values clamped to [0, 1].
fn set_chat_window_color(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let r = stack_f32(state, 2).unwrap_or(1.0).clamp(0.0, 1.0);
    let g = stack_f32(state, 3).unwrap_or(1.0).clamp(0.0, 1.0);
    let b = stack_f32(state, 4).unwrap_or(1.0).clamp(0.0, 1.0);
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.r = r;
        w.g = g;
        w.b = b;
    }
    Ok(0)
}

/// `SetChatWindowLocked(index, locked)` — defaults to true when omitted
/// (matches WoW: calling with no arg treats the window as locked).
fn set_chat_window_locked(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let locked = stack_truthy(state, 2, true);
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.locked = locked;
    }
    Ok(0)
}

/// `SetChatWindowUninteractable(index, uninteractable)` — defaults to true.
fn set_chat_window_uninteractable(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let uninteractable = stack_truthy(state, 2, true);
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.uninteractable = uninteractable;
    }
    Ok(0)
}

/// `AddChatWindowChannel(index, channel)` — subscribe window to channel.
/// Idempotent: re-adding a channel is a silent no-op.
fn add_chat_window_channel(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Some(channel)) = (stack_i32(state, 1), required_string(state, 2)) else {
        return Ok(0);
    };
    let mut st = window_entry(state, index)?;
    let zone_channel = window_channel_zone_id(&st, &channel);
    if let Some(w) = st.chat_windows.get_mut(&index) {
        let is_new_channel = w.channel_names.insert(channel.clone());
        if is_new_channel {
            w.channels.push(channel);
        }
    }
    drop(st);
    // The original ChatFrame:AddChannel stores this return in zoneChannelList.
    state.push(zone_channel.map(Val::Num).unwrap_or(Val::Nil));
    Ok(1)
}

/// Both selected ChatFrame.lua:179–194 callers remove a window subscription,
/// not the joined server channel. INFERRED: removal is idempotent.
fn remove_chat_window_channel(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Some(channel)) = (stack_i32(state, 1), required_string(state, 2)) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(window) = sim.chat_windows.get_mut(&index) {
        window.channel_names.remove(&channel);
        window.channels.retain(|name| name != &channel);
    }
    Ok(0)
}

/// `AddChatWindowMessages(index, group)` — subscribe window to message group.
/// Idempotent: re-adding a group is a silent no-op.
fn add_chat_window_messages(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Some(group)) = (stack_i32(state, 1), required_string(state, 2)) else {
        return Ok(0);
    };
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index)
        && !w.messages.iter().any(|message| message == &group)
    {
        w.messages.push(group);
    }
    Ok(0)
}

/// `RemoveChatWindowMessages(index, group)` — unsubscribe window from group.
fn remove_chat_window_messages(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Some(group)) = (stack_i32(state, 1), required_string(state, 2)) else {
        return Ok(0);
    };
    let mut st = window_entry(state, index)?;
    if let Some(w) = st.chat_windows.get_mut(&index) {
        w.messages.retain(|message| message != &group);
    }
    Ok(0)
}

/// `ChangeChatColor(channel, r, g, b)` — record a user color, keyed by
/// uppercase type name. INFERRED: the chat frames learn it from the event.
fn change_chat_color(state: &mut LuaState) -> LuaResult<u32> {
    let Some(channel) = required_string(state, 1) else {
        return Ok(0);
    };
    let r = stack_f32(state, 2).unwrap_or(1.0).clamp(0.0, 1.0);
    let g = stack_f32(state, 3).unwrap_or(1.0).clamp(0.0, 1.0);
    let b = stack_f32(state, 4).unwrap_or(1.0).clamp(0.0, 1.0);
    let name = channel.to_uppercase();
    borrow_state_mut(state)?
        .chat_type_colors
        .insert(name.clone(), (r, g, b));
    let color = chat_colors::color_arguments((r, g, b));
    chat_colors::fire_record(state, "UPDATE_CHAT_COLOR", &name, &color);
    Ok(0)
}

/// `SetChatColorNameByClass(group, on)` — Retail toggle behind the chat
/// "color names by class" option. Fires `UPDATE_CHAT_COLOR_NAME_BY_CLASS`
/// (name, bool) which the ChatFrameBase handler applies to
/// `ChatTypeInfo[group].colorNameByClass` (WHISPER also mirrors REPLY).
/// INFERRED: native event timing/order pending decomp answer.
#[cfg(feature = "retail-12-1-5")]
fn set_chat_color_name_by_class(state: &mut LuaState) -> LuaResult<u32> {
    let Some(group) = required_string(state, 1) else {
        return Ok(0);
    };
    let on = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    store_class_color_flag(&mut *borrow_state_mut(state)?, &group, on);
    let event = "UPDATE_CHAT_COLOR_NAME_BY_CLASS";
    chat_colors::fire_record(state, event, &group, &[Val::Bool(on)]);
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn store_class_color_flag(sim: &mut crate::lua_api::SimState, group: &str, on: bool) {
    let name = group.to_uppercase();
    if on {
        sim.chat_type_class_colors.insert(name);
    } else {
        sim.chat_type_class_colors.remove(&name);
    }
}

/// Original ChatFrame:RegisterForChannels consumes alternating channel names and zone IDs.
fn get_chat_window_channels(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let channels = {
        let sim = borrow_state(state)?;
        chat_window_channel_rows(&sim, index)
    };
    let count = 2 * channels.len();
    state.ensure_stack(state.top + count);
    for (name, zone_id) in channels {
        let name = create_string(state, &name);
        state.push(name);
        state.push(Val::Num(zone_id));
    }
    Ok(count as u32)
}

fn chat_window_channel_rows(sim: &crate::lua_api::SimState, index: i32) -> Vec<(String, f64)> {
    let Some(window) = sim.chat_windows.get(&index) else {
        return Vec::new();
    };
    window
        .channels
        .iter()
        .map(|name| {
            let zone_id = window_channel_zone_id(sim, name).unwrap_or(0.0);
            (name.clone(), zone_id)
        })
        .collect()
}

fn window_channel_zone_id(sim: &crate::lua_api::SimState, name: &str) -> Option<f64> {
    sim.chat_channels
        .iter()
        .position(|entry| entry.name == name)
        .map(|offset| super::channel_verbs::zone_channel_id(name, offset + 1))
}

/// INFERRED: selected Blizzard ChatFrameOverrides.lua passes all results to
/// Shared/ChatFrame.lua:RegisterForMessages(...), not a table.
fn get_chat_window_messages(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let messages = {
        let sim = borrow_state(state)?;
        sim.chat_windows
            .get(&index)
            .map(|window| window.messages.clone())
            .unwrap_or_default()
    };
    let count = messages.len() as u32;
    for group in messages {
        let value = create_string(state, &group);
        state.push(value);
    }
    Ok(count)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "SetChatWindowAlpha", set_chat_window_alpha)?;
    LuaApiMut::register_function(lua, "SetChatWindowSize", set_chat_window_size)?;
    LuaApiMut::register_function(lua, "SetChatWindowColor", set_chat_window_color)?;
    LuaApiMut::register_function(lua, "SetChatWindowLocked", set_chat_window_locked)?;
    LuaApiMut::register_function(
        lua,
        "SetChatWindowUninteractable",
        set_chat_window_uninteractable,
    )?;
    LuaApiMut::register_function(lua, "AddChatWindowChannel", add_chat_window_channel)?;
    LuaApiMut::register_function(lua, "RemoveChatWindowChannel", remove_chat_window_channel)?;
    LuaApiMut::register_function(lua, "AddChatWindowMessages", add_chat_window_messages)?;
    LuaApiMut::register_function(lua, "RemoveChatWindowMessages", remove_chat_window_messages)?;
    LuaApiMut::register_function(lua, "ChangeChatColor", change_chat_color)?;
    #[cfg(feature = "retail-12-1-5")]
    LuaApiMut::register_function(lua, "SetChatColorNameByClass", set_chat_color_name_by_class)?;
    LuaApiMut::register_function(lua, "GetChatWindowChannels", get_chat_window_channels)?;
    LuaApiMut::register_function(lua, "GetChatWindowMessages", get_chat_window_messages)?;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    layout::register_layout_verbs(lua)?;
    Ok(())
}
