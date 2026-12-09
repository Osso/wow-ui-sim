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
    #[cfg(feature = "client-retail")]
    LuaApiMut::register_function(lua, "ToggleWindowed", toggle_windowed)?;
    Ok(())
}

// R88h232 (70688) supports the inferred gxMaximize inversion and apply sequence.
// The native gate and effects beyond the simulator's two modes are unknown.
#[cfg(feature = "client-retail")]
fn toggle_windowed(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::set_cvar_verb::write_user_cvar;
    use crate::lua_api::methods::borrow_state;

    let maximized = borrow_state(state)?.cvars.get_bool("gxMaximize");
    let next = if maximized { "0" } else { "1" };
    write_user_cvar(state, "gxMaximize", next)?;
    update_window(state)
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
