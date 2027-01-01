//! Mouse-input probe globals backed by simulator input state.
//!
//! Migrates 2 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetCursorPosition()` → `(x, y)` in unscaled screen pixels from
//!   `SimState.mouse_position`, defaulting to `(0, 0)` when the cursor
//!   is unknown.
//! - `GetMouseFocus()`     → FrameRef for `SimState.hovered_frame`,
//!   or `nil` when the cursor isn't over any widget.

use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
use rilua::Val;
#[cfg(test)]
pub(crate) use sim_base::lua_api::globals::real::mouse_probes::set_cursor_visibility;
use sim_frames::lua_api::globals::real::mouse_probes::hide_cursor;
pub use sim_frames::lua_api::globals::real::mouse_probes::register_all;
use sim_frames::lua_api::globals::real::mouse_probes::show_cursor;

/// Classic Glue screens publish the cursor globals; the game screen does not.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) -> crate::Result<()> {
    if !crate::client_profile::ACTIVE.has_classic_glue() {
        return Ok(());
    }
    let mut lua = env.lua.borrow_mut();
    let registration = if is_glue {
        LuaApiMut::register_function(&mut *lua, "ShowCursor", show_cursor)?;
        LuaApiMut::register_function(&mut *lua, "HideCursor", hide_cursor)
    } else {
        LuaApiMut::set_global_val(&mut *lua, "ShowCursor", Val::Nil)?;
        LuaApiMut::set_global_val(&mut *lua, "HideCursor", Val::Nil)
    };
    registration?;
    Ok(())
}
