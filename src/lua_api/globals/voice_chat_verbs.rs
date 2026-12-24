//! Voice chat verbs over `SimState.voice_chat`.
//!
//! Migrates 4 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `VoiceChat_GetMicrophoneVolume()`  — returns current mic volume.
//! - `VoiceChat_SetMicrophoneVolume(v)` — set mic volume ∈ [0, 1].
//! - `VoiceChat_SetOutputVolume(v)`     — set output volume ∈ [0, 1].
//! - `VoiceChatHeadsetModeCheck()`      — flag `headset_mode = true`.
//!
//! No client documents an event for these calls, so they send none.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_f32(state: &mut LuaState, index: i32) -> Option<f32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as f32),
        _ => None,
    }
}

/// `VoiceChat_GetMicrophoneVolume()` — return `voice_chat.microphone_volume`.
fn get_microphone_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = borrow_state_mut(state)?.voice_chat.microphone_volume;
    state.push(Val::Num(volume as f64));
    Ok(1)
}

/// `VoiceChat_SetMicrophoneVolume(v)` — clamped to [0, 1].
fn set_microphone_volume(state: &mut LuaState) -> LuaResult<u32> {
    let Some(v) = stack_f32(state, 1) else {
        return Ok(0);
    };
    borrow_state_mut(state)?.voice_chat.microphone_volume = v.clamp(0.0, 1.0);
    Ok(0)
}

/// `VoiceChat_SetOutputVolume(v)` — clamped to [0, 1].
fn set_output_volume(state: &mut LuaState) -> LuaResult<u32> {
    let Some(v) = stack_f32(state, 1) else {
        return Ok(0);
    };
    borrow_state_mut(state)?.voice_chat.output_volume = v.clamp(0.0, 1.0);
    Ok(0)
}

/// `VoiceChatHeadsetModeCheck()` — flag `headset_mode = true`.
fn headset_mode_check(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.voice_chat.headset_mode = true;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "VoiceChat_GetMicrophoneVolume", get_microphone_volume)?;
    LuaApiMut::register_function(lua, "VoiceChat_SetMicrophoneVolume", set_microphone_volume)?;
    LuaApiMut::register_function(lua, "VoiceChat_SetOutputVolume", set_output_volume)?;
    LuaApiMut::register_function(lua, "VoiceChatHeadsetModeCheck", headset_mode_check)?;
    Ok(())
}
