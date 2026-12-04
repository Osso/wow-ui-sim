//! Apply the committed display mode when Blizzard finalizes a window change.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMode {
    Windowed,
    BorderlessFullscreen,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    // ClientDocumentation.lua: Retail 90; Forever 103.
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        LuaApiMut::register_function(lua, "UpdateWindow", update_window)?;
    }
    Ok(())
}

fn update_window(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let mode = if sim.cvars.get_bool("gxMaximize") {
        WindowMode::BorderlessFullscreen
    } else {
        WindowMode::Windowed
    };
    sim.pending_window_mode = Some(mode);
    Ok(0)
}
