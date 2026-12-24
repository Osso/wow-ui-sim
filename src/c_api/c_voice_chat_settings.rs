//! Supplied voice settings access, independent of transport and device catalogs.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::EventArg;
use crate::lua_api::SimState;
use crate::lua_api::client_events;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::vm::{gc::arena::GcRef, table::Table};
use rilua::{LuaResult, Val, runtime_error};

pub(super) mod forever;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(state, namespace, "CanAccessSettings", query_settings_access)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        forever::register(state, namespace)?;
        table_set_rust_fn_static(state, namespace, "SetOutputVolume", set_output_volume)?;
        forever::register_capture(state, namespace)?;
        register_control_settings(state, namespace)?;
        register_mute_controls(state, namespace)?;
    }
    Ok(())
}

fn query_settings_access(state: &mut LuaState) -> LuaResult<u32> {
    let access = borrow_state(state)?.voice_chat.can_access_settings;
    let access = access.ok_or_else(|| {
        runtime_error("C_VoiceChat.CanAccessSettings: settings access has not been supplied")
    })?;
    state.push(Val::Bool(access));
    Ok(1)
}

// The shared Audio.lua sliders present volume and sensitivity as 0..100.
const VOICE_MAX_VALUE: f64 = 100.0;
const VAD_CVAR: &str = "VoiceVADSensitivity";
const MODE_CVAR: &str = "VoiceCommunicationMode";

fn register_control_settings(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetInputVolume", input_volume)?;
    table_set_rust_fn_static(state, namespace, "SetInputVolume", set_input_volume)?;
    table_set_rust_fn_static(state, namespace, "GetVADSensitivity", vad_sensitivity)?;
    table_set_rust_fn_static(state, namespace, "SetVADSensitivity", set_vad_sensitivity)?;
    table_set_rust_fn_static(state, namespace, "GetCommunicationMode", communication_mode)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetCommunicationMode",
        set_communication_mode,
    )
}

fn input_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = f64::from(borrow_state(state)?.voice_chat.microphone_volume);
    state.push(Val::Num((volume * VOICE_MAX_VALUE).round()));
    Ok(1)
}

fn set_input_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = read_slider_value(state)?;
    borrow_state_mut(state)?.voice_chat.microphone_volume = (volume / VOICE_MAX_VALUE) as f32;
    borrow_state_mut(state)?
        .cvars
        .set("VoiceInputVolume", &volume.to_string());
    Ok(0)
}

fn read_slider_value(state: &LuaState) -> LuaResult<f64> {
    let value = f64::from_stack(state, 1)?;
    if !(0.0..=VOICE_MAX_VALUE).contains(&value) {
        return Err(runtime_error(
            "Voice slider value must be between 0 and 100",
        ));
    }
    Ok(value)
}

fn query_numeric_cvar(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .cvars
        .get(name)
        .and_then(|value| value.parse::<f64>().ok());
    state.push(value.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn vad_sensitivity(state: &mut LuaState) -> LuaResult<u32> {
    query_numeric_cvar(state, VAD_CVAR)
}

fn set_vad_sensitivity(state: &mut LuaState) -> LuaResult<u32> {
    let sensitivity = read_slider_value(state)?;
    borrow_state_mut(state)?
        .cvars
        .set(VAD_CVAR, &sensitivity.to_string());
    Ok(0)
}

fn communication_mode(state: &mut LuaState) -> LuaResult<u32> {
    query_numeric_cvar(state, MODE_CVAR)
}

fn set_communication_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = i32::from_stack(state, 1)?;
    // CommunicationMode enum: PushToTalk = 0, OpenMic = 1.
    if !matches!(mode, 0 | 1) {
        return Err(runtime_error("Invalid CommunicationMode"));
    }
    if store_communication_mode(&mut *borrow_state_mut(state)?, mode) {
        client_events::signal(
            state,
            "VOICE_CHAT_COMMUNICATION_MODE_CHANGED",
            &[EventArg::Number(f64::from(mode))],
        )?;
    }
    Ok(0)
}

/// Returns whether the mode changed.
fn store_communication_mode(sim: &mut SimState, mode: i32) -> bool {
    let value = mode.to_string();
    if sim.cvars.get(MODE_CVAR).as_deref() == Some(value.as_str()) {
        return false;
    }
    sim.cvars.set(MODE_CVAR, &value);
    true
}

fn register_mute_controls(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "SetMuted", set_muted)?;
    table_set_rust_fn_static(state, namespace, "SetDeafened", set_deafened)?;
    table_set_rust_fn_static(state, namespace, "ToggleMuted", toggle_muted)?;
    table_set_rust_fn_static(state, namespace, "ToggleDeafened", toggle_deafened)
}

fn apply_muted(state: &mut LuaState, muted: bool) -> LuaResult<u32> {
    let previous = std::mem::replace(&mut borrow_state_mut(state)?.voice_chat.muted, muted);
    if previous != muted {
        signal_flag(state, "VOICE_CHAT_MUTED_CHANGED", muted)?;
    }
    Ok(0)
}

fn apply_deafened(state: &mut LuaState, deafened: bool) -> LuaResult<u32> {
    let previous = std::mem::replace(&mut borrow_state_mut(state)?.voice_chat.deafened, deafened);
    if previous != deafened {
        signal_flag(state, "VOICE_CHAT_DEAFENED_CHANGED", deafened)?;
    }
    Ok(0)
}

fn signal_flag(state: &mut LuaState, event: &str, value: bool) -> LuaResult<()> {
    client_events::signal(state, event, &[EventArg::Boolean(value)])
}

fn set_muted(state: &mut LuaState) -> LuaResult<u32> {
    apply_muted(state, bool::from_stack(state, 1)?)
}

fn set_deafened(state: &mut LuaState) -> LuaResult<u32> {
    apply_deafened(state, bool::from_stack(state, 1)?)
}

fn toggle_muted(state: &mut LuaState) -> LuaResult<u32> {
    let muted = borrow_state(state)?.voice_chat.muted;
    apply_muted(state, !muted)
}

fn toggle_deafened(state: &mut LuaState) -> LuaResult<u32> {
    let deafened = borrow_state(state)?.voice_chat.deafened;
    apply_deafened(state, !deafened)
}

fn set_output_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = read_slider_value(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.voice_chat.output_volume = (volume / VOICE_MAX_VALUE) as f32;
    sim.cvars.set("VoiceOutputVolume", &volume.to_string());
    Ok(0)
}
