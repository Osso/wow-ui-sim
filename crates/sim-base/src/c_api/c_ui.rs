//! Owner-serviced UI lifecycle requests, shared with the legacy ReloadUI global.

use crate::lua_api::globals::real::protected_globals::refused_inside;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// In the world, add-on code can reload only while a script or a binding of a key or a mouse
/// button runs (VERIFIED, clean room 455 and 554).
pub fn reload_refused(state: &mut LuaState) -> LuaResult<bool> {
    Ok(crate::lua_api::methods::borrow_state(state)?.in_world
        && refused_inside(state, "C_UI.Reload")?)
}
