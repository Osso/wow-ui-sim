//! `C_Sound.PlaySoundWithOptions`: the parsed `PlaySoundParams` request is
//! recorded on simulator state and forwarded to the audio sink when one exists.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state_mut, table_get, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// One `PlaySoundParams` request as passed by Lua (SoundDocumentation.lua).
#[derive(Clone, Debug, PartialEq)]
pub struct PlaySoundRequest {
    pub sound_kit_id: u32,
    /// `UISoundSubType` channel name; `None` selects the documented default.
    pub ui_sound_sub_type: Option<String>,
    pub force_no_duplicates: bool,
    pub run_finish_callback: bool,
    pub override_priority: Option<f64>,
    /// Linear 0..1 volume scale applied to this one sound.
    pub volume_override: Option<f64>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Sound")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "PlaySoundWithOptions",
        play_sound_with_options,
    )
}

fn field(state: &mut LuaState, params: Val, name: &str) -> Val {
    table_get(state, params, name)
}

fn optional_number(state: &mut LuaState, params: Val, name: &str) -> LuaResult<Option<f64>> {
    match field(state, params, name) {
        Val::Nil => Ok(None),
        Val::Num(value) if value.is_finite() => Ok(Some(value)),
        _ => Err(runtime_error(format!(
            "PlaySoundParams.{name} must be a number"
        ))),
    }
}

fn defaulted_bool(state: &mut LuaState, params: Val, name: &str) -> LuaResult<bool> {
    match field(state, params, name) {
        Val::Nil => Ok(false),
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error(format!(
            "PlaySoundParams.{name} must be a boolean"
        ))),
    }
}

fn read_request(state: &mut LuaState, params: Val) -> LuaResult<PlaySoundRequest> {
    if !matches!(params, Val::Table(_)) {
        return Err(runtime_error(
            "PlaySoundWithOptions requires a PlaySoundParams table",
        ));
    }
    let Some(sound_kit_id) = optional_number(state, params, "soundKitID")? else {
        return Err(runtime_error("PlaySoundParams.soundKitID is required"));
    };
    let sub_type = field(state, params, "uiSoundSubType");
    let ui_sound_sub_type = match sub_type {
        Val::Nil => None,
        _ => val_to_string(state, sub_type),
    };
    Ok(PlaySoundRequest {
        sound_kit_id: sound_kit_id as u32,
        ui_sound_sub_type,
        force_no_duplicates: defaulted_bool(state, params, "forceNoDuplicates")?,
        run_finish_callback: defaulted_bool(state, params, "runFinishCallback")?,
        override_priority: optional_number(state, params, "overridePriority")?,
        volume_override: optional_number(state, params, "volumeOverride")?,
    })
}

/// Record modeled playback for a fresh handle (or an idle synthetic one).
/// Handles stay modeled when no audio sink produced them natively.
fn record_handle(
    sim: &mut crate::lua_api::SimState,
    handle: Option<u32>,
    volume: f64,
) -> Option<u32> {
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    {
        let id = handle.unwrap_or_else(|| next_synthetic_handle(sim));
        sim.sound_handles.insert(id, (volume, true));
        Some(id)
    }
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    {
        let _ = (sim, volume);
        handle
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn next_synthetic_handle(sim: &crate::lua_api::SimState) -> u32 {
    sim.sound_handles.keys().max().map_or(1, |max| max + 1)
}

fn play_sound_with_options(state: &mut LuaState) -> LuaResult<u32> {
    let params = stack_val(state, 1);
    let request = read_request(state, params)?;
    let volume = request.volume_override.unwrap_or(1.0);
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_kit_requested = Some(request.sound_kit_id);
    let handle = sim.sound_manager.as_mut().and_then(|manager| {
        let handle = manager.play_sound(request.sound_kit_id)?;
        if let Some(volume) = request.volume_override {
            manager.set_volume(handle, volume as f32);
        }
        Some(handle)
    });
    sim.last_sound_request = Some(request);
    let recorded = record_handle(&mut sim, handle, volume);
    drop(sim);
    // Base behavior (no sink, no result) is kept off the modeled profiles;
    // there the recorded handle publishes as (true, handle).
    let Some(handle) = recorded.or(handle) else {
        return Ok(0);
    };
    state.push(Val::Bool(true));
    state.push(Val::Num(f64::from(handle)));
    Ok(2)
}
