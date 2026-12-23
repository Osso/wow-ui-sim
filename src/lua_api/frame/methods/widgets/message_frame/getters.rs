//! Simple getters/setters: clear, num_messages, max_lines, fading, time_visible,
//! fade_duration, fade_power, insert_mode, text_copyable, has_message_by_id,
//! get_message_info.

use super::super::shared::{opt_string, val_to_bool, val_to_f64};
use super::scroll::message_frame_scroll_limit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_id_from_stack};
use crate::lua_bridge::{IntoStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(in super::super) fn clear(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(data) = sim.message_frames.get_mut(&id) {
        data.messages.clear();
        data.pending_wrath_messages.clear();
        data.scroll_offset = 0;
    }
    Ok(0)
}

pub(super) fn clear_text(state: &mut LuaState) -> LuaResult<u32> {
    clear(state)
}

pub(super) fn get_num_messages(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let access_id = read_history_access_id(state, 2);
    let sim = borrow_state(state)?;
    let count = sim
        .message_frames
        .get(&id)
        .map(|d| {
            d.messages
                .iter()
                .filter(|message| access_id.is_none() || message.access_id == access_id)
                .count()
        })
        .unwrap_or(0) as f64;
    drop(sim);
    count.into_stack(state)
}

pub(super) fn set_max_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    let data = sim.message_frames.entry(id).or_default();
    data.max_lines = max.max(1) as usize;
    while data.messages.len() > data.max_lines {
        super::scroll::truncate_messages(data);
    }
    data.scroll_offset = data
        .scroll_offset
        .clamp(0, message_frame_scroll_limit(data));
    data.display_dirty = true;
    Ok(0)
}

pub(super) fn get_max_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.max_lines)
        .unwrap_or(120) as f64;
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_fading(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    sim.message_frames.entry(id).or_default().fading = value;
    Ok(0)
}

pub(super) fn get_fading(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.fading)
        .unwrap_or(true);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_time_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    let data = sim.message_frames.entry(id).or_default();
    data.time_visible = v;
    for message in &mut data.messages {
        if let Some(timers) = &mut message.wrath_timers
            && timers.time_left != 0.0
        {
            timers.time_left = v;
        }
    }
    Ok(0)
}

pub(super) fn get_time_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.time_visible)
        .unwrap_or(10.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_fade_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    let data = sim.message_frames.entry(id).or_default();
    data.fade_duration = v;
    for message in &mut data.messages {
        if let Some(timers) = &mut message.wrath_timers
            && timers.fade_left != 0.0
        {
            timers.fade_left = v;
        }
    }
    Ok(0)
}

pub(super) fn get_fade_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.fade_duration)
        .unwrap_or(3.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_fade_power(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    sim.message_frames.entry(id).or_default().fade_power = v;
    Ok(0)
}

pub(super) fn get_fade_power(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.fade_power)
        .unwrap_or(1.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_insert_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = opt_string(state, 2).unwrap_or_else(|| "BOTTOM".to_string());
    let mut sim = borrow_state_mut(state)?;
    sim.message_frames.entry(id).or_default().insert_mode = mode;
    Ok(0)
}

pub(super) fn get_insert_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = {
        let sim = borrow_state(state)?;
        sim.message_frames
            .get(&id)
            .map(|d| d.insert_mode.clone())
            .unwrap_or_else(|| "BOTTOM".to_string())
    };
    let v = create_string(state, &mode);
    v.into_stack(state)
}

pub(super) fn set_text_copyable(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    sim.message_frames.entry(id).or_default().text_copyable = v;
    Ok(0)
}

pub(super) fn is_text_copyable(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .message_frames
        .get(&id)
        .map(|d| d.text_copyable)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn has_message_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let msg_id = val_to_f64(stack_val(state, 2)) as i64;
    let sim = borrow_state(state)?;
    let found = sim
        .message_frames
        .get(&id)
        .map(|d| d.messages.iter().any(|m| m.message_id == Some(msg_id)))
        .unwrap_or(false);
    drop(sim);
    found.into_stack(state)
}

pub(super) fn get_message_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let index = val_to_f64(stack_val(state, 2)) as i32;
    let access_id = read_history_access_id(state, 3);
    if cfg!(feature = "client-wrath") {
        return push_wrath_message_info(state, id, index, access_id);
    }
    if let Some(access_id) = access_id {
        return push_filtered_message_info(state, id, index, access_id);
    }
    push_color_message_info(state, id, index)
}

fn read_history_access_id(state: &LuaState, index: i32) -> Option<i64> {
    super::add::read_optional_id(state, index)
        .filter(|id| !cfg!(feature = "client-wrath") || *id != 0)
}

fn push_wrath_message_info(
    state: &mut LuaState,
    id: u64,
    index: i32,
    access_id: Option<i64>,
) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let message = sim.message_frames.get(&id).and_then(|data| {
        data.messages
            .iter()
            .filter(|message| access_id.is_none() || message.access_id == access_id)
            .nth(index.checked_sub(1).unwrap_or(-1) as usize)
            .cloned()
    });
    drop(sim);
    let message =
        message.ok_or_else(|| runtime_error("GetMessageInfo: message index out of range"))?;
    let text = create_string(state, &message.text);
    text.into_stack(state)?;
    message.access_id.unwrap_or(0).into_stack(state)?;
    message.message_id.unwrap_or(0).into_stack(state)?;
    message.extra_data.unwrap_or(0).into_stack(state)?;
    Ok(4)
}

fn push_color_message_info(state: &mut LuaState, id: u64, index: i32) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let (text, values) = sim
        .message_frames
        .get(&id)
        .and_then(|data| data.messages.get((index - 1) as usize))
        .map(|message| {
            (
                message.text.clone(),
                [
                    message.r as f64,
                    message.g as f64,
                    message.b as f64,
                    message.a as f64,
                    message.timestamp,
                ],
            )
        })
        .unwrap_or((String::new(), [1.0, 1.0, 1.0, 1.0, 0.0]));
    drop(sim);
    let text = create_string(state, &text);
    text.into_stack(state)?;
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(6)
}

fn push_filtered_message_info(
    state: &mut LuaState,
    id: u64,
    index: i32,
    access_id: i64,
) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let message = sim.message_frames.get(&id).and_then(|data| {
        data.messages
            .iter()
            .filter(|message| message.access_id == Some(access_id))
            .nth(index.checked_sub(1).unwrap_or(-1) as usize)
            .cloned()
    });
    drop(sim);
    let Some(message) = message else {
        return Ok(0);
    };
    let text = create_string(state, &message.text);
    text.into_stack(state)?;
    message.access_id.into_stack(state)?;
    message.message_id.into_stack(state)?;
    message.extra_data.into_stack(state)?;
    Ok(4)
}
