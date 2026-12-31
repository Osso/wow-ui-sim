//! The running sounds that `C_Sound.IsPlaying` and `C_Sound.GetSoundScaledVolume` read.
//! Without a sound device a Classic client has none: its `PlaySound` gives no handle.

use crate::c_api::helpers::{ensure_namespace, read_untainted_value};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Sound")?;
    table_set_rust_fn_static(state, namespace, "GetSoundScaledVolume", scaled_volume)?;
    table_set_rust_fn_static(state, namespace, "IsPlaying", is_playing)
}

// INFERRED: with no device, playback lasts until an explicit StopSound.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[derive(Default)]
pub(crate) struct HeadlessPlayback {
    last_handle: u32,
    volumes: std::collections::HashMap<u32, f64>,
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
impl HeadlessPlayback {
    pub(super) fn play(&mut self, volume: f64) -> Option<u32> {
        self.last_handle = self.last_handle.checked_add(1)?;
        self.volumes.insert(self.last_handle, volume);
        Some(self.last_handle)
    }

    pub(crate) fn stop(&mut self, handle: u32) {
        self.volumes.remove(&handle);
    }
}

fn playing_volume(state: &LuaState, api: &str) -> LuaResult<Option<f64>> {
    let (value, _) = read_untainted_value(state, 1, api, "Expected a numeric sound handle")?;
    let Val::Num(number) = value else {
        return Err(runtime_error(format!(
            "{api} expects a numeric sound handle"
        )));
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
    let volume = playing_volume(state, "C_Sound.GetSoundScaledVolume")?;
    state.push(Val::Num(volume.unwrap_or(0.0)));
    Ok(1)
}

fn is_playing(state: &mut LuaState) -> LuaResult<u32> {
    let volume = playing_volume(state, "C_Sound.IsPlaying")?;
    state.push(Val::Bool(volume.is_some()));
    Ok(1)
}
