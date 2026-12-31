//! `DetectWowMouse`: the simulator has no gaming mouse.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "DetectWowMouse", detect_wow_mouse)?;
    Ok(())
}

/// VERIFIED (clean-room 542, Retail and Forever), INFERRED for Wrath: without the device the client sends
/// this event, and its setting is off again. The message box of Wrath asks to turn the option off
/// (UIParent.lua:1133, StaticPopup.lua:2696).
fn detect_wow_mouse(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "WOW_MOUSE_NOT_FOUND", &[])?;
    Ok(0)
}
