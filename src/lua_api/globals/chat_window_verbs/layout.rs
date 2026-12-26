//! Chat window layout in `SimState.chat_windows`.

use super::{chat_colors, stack_f32, stack_i32, window_entry};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::ChatWindow;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::collections::HashMap;

mod retail_defaults;

/// First-login General and Combat Log windows; additional windows remain lazy.
pub(super) fn default_windows() -> HashMap<i32, ChatWindow> {
    (1..=2)
        .map(|index| {
            let mut window = ChatWindow::for_index(index);
            window.messages = retail_defaults::default_message_groups(index);
            (index, window)
        })
        .collect()
}

fn set_chat_window_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let Some(name) = Option::<String>::from_stack(state, 2).ok().flatten() else {
        return Ok(0);
    };
    window_entry(state, index)?
        .chat_windows
        .get_mut(&index)
        .unwrap()
        .name = name;
    Ok(0)
}

fn set_chat_window_shown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let shown = matches!(stack_val(state, 2), Val::Bool(true));
    window_entry(state, index)?
        .chat_windows
        .get_mut(&index)
        .unwrap()
        .shown = shown;
    Ok(0)
}

fn set_chat_window_docked(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let docked_index = stack_i32(state, 2);
    window_entry(state, index)?
        .chat_windows
        .get_mut(&index)
        .unwrap()
        .docked_index = docked_index;
    Ok(0)
}

fn set_chat_window_saved_dimensions(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let width = stack_f32(state, 2);
    let height = stack_f32(state, 3);
    let mut sim = window_entry(state, index)?;
    let window = sim.chat_windows.get_mut(&index).unwrap();
    window.saved_width = width;
    window.saved_height = height;
    Ok(0)
}

fn get_chat_window_saved_dimensions(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };
    let (width, height) = {
        let sim = borrow_state_mut(state)?;
        let window = sim.chat_windows.get(&index);
        (
            window.and_then(|value| value.saved_width),
            window.and_then(|value| value.saved_height),
        )
    };
    state.push(width.map_or(Val::Nil, |n| Val::Num(n.into())));
    state.push(height.map_or(Val::Nil, |n| Val::Num(n.into())));
    Ok(2)
}

fn set_chat_window_saved_position(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let point = Option::<String>::from_stack(state, 2).ok().flatten();
    let x_offset = stack_f32(state, 3);
    let y_offset = stack_f32(state, 4);
    let mut sim = window_entry(state, index)?;
    let window = sim.chat_windows.get_mut(&index).unwrap();
    window.saved_point = point;
    window.saved_x_offset = x_offset;
    window.saved_y_offset = y_offset;
    Ok(0)
}

fn get_chat_window_saved_position(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(3);
    };
    let (point, x_offset, y_offset) = {
        let sim = borrow_state_mut(state)?;
        let window = sim.chat_windows.get(&index);
        (
            window.and_then(|value| value.saved_point.clone()),
            window.and_then(|value| value.saved_x_offset),
            window.and_then(|value| value.saved_y_offset),
        )
    };
    let point_value = point.map_or(Val::Nil, |value| create_string(state, &value));
    state.push(point_value);
    state.push(x_offset.map_or(Val::Nil, |n| Val::Num(n.into())));
    state.push(y_offset.map_or(Val::Nil, |n| Val::Num(n.into())));
    Ok(3)
}

fn get_chat_window_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(1);
    let window = {
        let sim = borrow_state_mut(state)?;
        sim.chat_windows.get(&index).cloned()
    }
    .unwrap_or_else(|| ChatWindow::for_index(index));
    let name = create_string(state, &window.name);
    state.push(name);
    for value in [window.font_size, window.r, window.g, window.b, window.alpha] {
        state.push(Val::Num(value.into()));
    }
    state.push(Val::Bool(window.shown));
    state.push(Val::Bool(window.locked));
    state.push(
        window
            .docked_index
            .map_or(Val::Nil, |index| Val::Num(index.into())),
    );
    state.push(Val::Bool(window.uninteractable));
    Ok(10)
}

// INFERRED from Forever FloatingChatFrame.lua:1862–1902: the original
// caller resets the visible tabs and passes the current default font size.
fn reset_chat_windows(state: &mut LuaState) -> LuaResult<u32> {
    let size = f32::from_stack(state, 1)?;
    let names = reset_window_names(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        restore_window_records(&mut sim, names, size);
        retail_defaults::restore_routing(&mut sim);
        sim.chat_type_colors.clear();
    }
    publish_chat_settings(state)?;
    Ok(0)
}

// R88h165 §7: both original reset callers request Voice only when enabled.
fn reset_window_names(state: &mut LuaState) -> LuaResult<Vec<String>> {
    let speech_enabled = crate::c_api::forever_startup::read_current_cvar(state, "speechToText")?
        .as_deref()
        == Some("1");
    let voice_enabled = {
        let sim = borrow_state(state)?;
        (speech_enabled && sim.voice_chat.is_transcribing) || sim.voice_chat.is_speak_for_me_active
    };
    let keys = if voice_enabled {
        &["GENERAL", "COMBAT_LOG", "VOICE"][..]
    } else {
        &["GENERAL", "COMBAT_LOG"][..]
    };
    Ok(keys
        .iter()
        .map(|key| {
            let value = crate::c_api::global_val(state, key);
            crate::lua_api::methods::val_to_string(state, value).unwrap_or_default()
        })
        .collect())
}

fn restore_window_records(sim: &mut crate::lua_api::SimState, names: Vec<String>, size: f32) {
    sim.chat_windows.clear();
    for (offset, name) in names.into_iter().enumerate() {
        let index = offset as i32 + 1;
        let mut window = ChatWindow::for_index(index);
        window.name = name;
        window.font_size = size;
        window.shown = true;
        window.docked_index = Some(index);
        sim.chat_windows.insert(index, window);
    }
}

pub(super) fn register_layout_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ResetChatWindows", reset_chat_windows)?;
    #[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
    LuaApiMut::register_function(lua, "ResetChatColors", reset_chat_colors)?;
    LuaApiMut::register_function(lua, "GetChatWindowInfo", get_chat_window_info)?;
    LuaApiMut::register_function(lua, "SetChatWindowName", set_chat_window_name)?;
    LuaApiMut::register_function(lua, "SetChatWindowShown", set_chat_window_shown)?;
    LuaApiMut::register_function(lua, "SetChatWindowDocked", set_chat_window_docked)?;
    #[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
    LuaApiMut::register_function(lua, "RedockChatWindows", redock_chat_windows)?;
    register_saved_geometry_verbs(lua)
}

fn register_saved_geometry_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "GetChatWindowSavedDimensions",
        get_chat_window_saved_dimensions,
    )?;
    LuaApiMut::register_function(
        lua,
        "SetChatWindowSavedDimensions",
        set_chat_window_saved_dimensions,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetChatWindowSavedPosition",
        get_chat_window_saved_position,
    )?;
    LuaApiMut::register_function(
        lua,
        "SetChatWindowSavedPosition",
        set_chat_window_saved_position,
    )?;
    Ok(())
}

// VERIFIED R88h165 §7 (Retail 70688), INFERRED on the classics: enabled slots keep their own numeric order.
#[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
fn redock_chat_windows(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let main = sim
            .chat_windows
            .entry(1)
            .or_insert_with(|| ChatWindow::for_index(1));
        main.docked_index = Some(1);
        main.saved_width = Some(430.0);
        main.saved_height = Some(120.0);
        for (&index, window) in &mut sim.chat_windows {
            if (2..=10).contains(&index) && window.shown {
                window.docked_index = Some(index);
            }
        }
    }
    fire_named_event_state(state, "UPDATE_CHAT_WINDOWS", &[]);
    Ok(0)
}

// VERIFIED on Mists, INFERRED on the others: this reset sends no event.
#[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
fn reset_chat_colors(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.chat_type_colors.clear();
    Ok(0)
}

fn publish_chat_settings(state: &mut LuaState) -> rilua::LuaResult<()> {
    let sim = crate::lua_api::methods::state_handle(state)?;
    chat_colors::send_chat_settings(&sim, |event, name, tail| match name {
        Some(name) => chat_colors::fire_record(state, event, name, tail),
        None => fire_named_event_state(state, event, tail),
    });
    Ok(())
}
