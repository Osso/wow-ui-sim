//! Profile defaults, separate from saved Edit Mode layout selection.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Modeled default preset (Modern = 0). VERIFIED (Q8): a native
/// `GetEditModeDefaultLayout` exists on Forever and PTR only and returns
/// one number (2 when a global flag byte == 1, otherwise a manager byte
/// +0x72); what sets either input is UNKNOWN. The Forever 1.60.1.69913
/// capture observed 0; PTR shares this modeled value until evidence
/// distinguishes it (recorded in the spec).
const DEFAULT_LAYOUT_MODERN: u32 = 0;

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
    state.push(Val::Num(DEFAULT_LAYOUT_MODERN as f64));
    Ok(1)
}
