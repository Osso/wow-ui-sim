//! Profile defaults, separate from saved Edit Mode layout selection.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED (Q8): a native `GetEditModeDefaultLayout` exists on Forever
/// and PTR only and returns one 0-based number: 2 when the global byte == 1
/// (INFERRED: the gamepad interface style, see item 55), otherwise the
/// manager's +0x72 byte (1 with the experience preset). GetLayouts falls back
/// to the same default. PTR's initial byte is UNKNOWN and shares the modeled 0.

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // VERIFIED (Q8): Forever and PTR only; absent on Retail and Mists.
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Ptr
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_EditMode")?;
    table_set_rust_fn_static(state, namespace, "GetEditModeDefaultLayout", default_layout)
}

fn default_layout(state: &mut LuaState) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        let gamepad = sim.input_interface_style == sim_input::InputInterfaceStyle::Gamepad;
        sim.edit_mode_cache.default_layout_number(gamepad)
    };
    state.push(Val::Num(value));
    Ok(1)
}
