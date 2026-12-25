//! `SetSecurityDisableSetText`: the error for a blocked Lua text write.

use crate::lua_api::frame::methods::button_anchor_hierarchy::region_label;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::taint::error_with_taint_if_tainted;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Raise the client error when the box `id` blocks the Lua method `method`, for secure and
/// tainted callers alike. No `ADDON_ACTION_*` event fires (clean-room 266). Typed characters and
/// native writers do not call the Lua methods, so they bypass this check.
pub(crate) fn ensure_lua_text_allowed(state: &LuaState, id: u64, method: &str) -> LuaResult<()> {
    let label = {
        let sim = borrow_state(state)?;
        match sim.widgets.get(id) {
            Some(frame) if frame.editbox_rejects_lua_text() => region_label(&sim, id),
            _ => return Ok(()),
        }
    };
    Err(error_with_taint_if_tainted(
        state,
        &format!("{label}:{method}(): Call is illegal when disabled by security settings."),
    ))
}
