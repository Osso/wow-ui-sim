//! Sound-kit requests share one model across C_Sound and the legacy global.

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod options;
#[cfg(not(feature = "client-wrath"))]
mod playback;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub use options::PlaySoundRequest;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) use playback::HeadlessPlayback;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[cfg(feature = "client-wrath")]
pub fn request_named_sound(
    state: &mut LuaState,
    name: Vec<u8>,
    sound_kit_id: Option<u32>,
) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.last_sound_name_requested = Some(name);
        sim.last_sound_kit_requested = None;
    }
    match sound_kit_id {
        Some(kit) => request_sound_kit(state, kit),
        None => Ok(0),
    }
}

pub fn request_sound_kit(state: &mut LuaState, sound_kit_id: u32) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_kit_requested = Some(sound_kit_id);
    if let Some(manager) = sim.sound_manager.as_mut() {
        let _ = manager.play_sound(sound_kit_id);
    }
    Ok(0)
}
