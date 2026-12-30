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
    // The captures of Mists and Era have the three functions too.
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "UpdateWindow", update_window)?;
    }
    #[cfg(any(modern_retail_api, classic_client_api))]
    LuaApiMut::register_function(lua, "RestartGx", restart_graphics)?;
    #[cfg(any(feature = "retail-12-1-5", classic_client_api))]
    LuaApiMut::register_function(lua, "ToggleWindowed", toggle_windowed)?;
    Ok(())
}

/// VERIFIED (clean-room answer 508): the restart runs after the call and then sends
/// `GX_RESTARTED`. The simulator's renderer has nothing to restart.
#[cfg(any(modern_retail_api, classic_client_api))]
fn restart_graphics(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.events.push(crate::event::Event {
        name: "GX_RESTARTED".to_string(),
        args: Vec::new(),
    });
    Ok(0)
}

// R88h232 (70688) supports the inferred gxMaximize inversion and apply sequence.
// The native gate and effects beyond the simulator's two modes are unknown.
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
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
