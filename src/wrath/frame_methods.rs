//! Wrath-only no-op frame method stubs.
//!
//! These methods existed in the Wrath client but were removed or moved in
//! later retail builds. Stubbed here so wrath addon code does not crash on
//! missing method errors.
//!
//! Compiled under `client-wrath`, `client-mists`, `client-era`, and `client-anniversary`.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_frames::wrath::frame_methods::browser_navigate;
use sim_frames::wrath::frame_methods::ignore_depth;
use sim_frames::wrath::frame_methods::set_player_texture_height;
use sim_frames::wrath::frame_methods::set_player_texture_width;

pub fn register_all(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    super::backdrop::register(state, mt)?;
    table_set_rust_fn_static(state, mt, "IgnoreDepth", ignore_depth)?;
    table_set_rust_fn_static(
        state,
        mt,
        "SetPlayerTextureHeight",
        set_player_texture_height,
    )?;
    table_set_rust_fn_static(state, mt, "SetPlayerTextureWidth", set_player_texture_width)?;
    table_set_rust_fn_static(state, mt, "OpenTicket", browser_navigate)?;
    Ok(())
}
