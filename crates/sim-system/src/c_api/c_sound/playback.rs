//! The running sounds that `C_Sound.IsPlaying` and `C_Sound.GetSoundScaledVolume` read.
//! Without a sound device a Classic client has none: its `PlaySound` gives no handle.

use crate::c_api::helpers::{ensure_namespace, read_untainted_value};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Sound")?;
    table_set_rust_fn_static(state, namespace, "GetSoundScaledVolume", scaled_volume)?;
    table_set_rust_fn_static(state, namespace, "IsPlaying", is_playing)
}

fn playing_volume(state: &LuaState, usage: &str) -> LuaResult<Option<f64>> {
    let (value, _) = read_untainted_value(state, 1, usage)?;
    let Val::Num(number) = value else {
        return Err(usage_error(state, 1, usage));
    };
    let handle = number as u32;
    if f64::from(handle) != number {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    Ok(match &sim.sound_manager {
        Some(manager) => manager.playing_volume(handle).map(f64::from),
        #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
        None => sim.headless_playback.volumes.get(&handle).copied(),
        #[cfg(classic_client_api)]
        None => None,
    })
}

fn scaled_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = playing_volume(
        state,
        "Usage: local scaledVolume = C_Sound.GetSoundScaledVolume(soundHandle)",
    )?;
    state.push(Val::Num(volume.unwrap_or(0.0)));
    Ok(1)
}

fn is_playing(state: &mut LuaState) -> LuaResult<u32> {
    let volume = playing_volume(
        state,
        "Usage: local isPlaying = C_Sound.IsPlaying(soundHandle)",
    )?;
    state.push(Val::Bool(volume.is_some()));
    Ok(1)
}
