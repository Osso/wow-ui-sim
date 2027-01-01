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

/// Wrath frame method that controlled depth-buffer interactions. No-op stub.
fn ignore_depth(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Wrath PlayerModel method. No-op stub.
fn set_player_texture_height(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Companion to `SetPlayerTextureHeight` — wrath Minimap calls
/// `Minimap:SetPlayerTextureWidth(40)` during init.
fn set_player_texture_width(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Classic Browser frame method. The simulator has no embedded browser
/// engine, so navigation records no external side effect but must be callable
/// by HelpFrame and other Blizzard panels.
fn browser_navigate(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
