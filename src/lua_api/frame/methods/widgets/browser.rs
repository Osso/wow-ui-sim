//! Browser widget navigation methods.
//!
//! The simulator has no embedded browser engine. Help navigation reports the
//! unsupported service through the original browser proxy failure event.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub(super) fn register_browser(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "NavigateHome", navigate)?;
    // Not a native method in the Retail 70688 and Forever 70707 images (supplier
    // UNKNOWN), but Blizzard_PhotoSharingBrowser.lua:66 calls it on a Browser.
    table_set_rust_fn_static(state, mt, "NavigateTo", navigate)?;
    Ok(())
}

fn navigate(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(feature = "client-wowforever") && is_help_browser(state)? {
        // INFERRED R88h121: report the unavailable proxy rather than load indefinitely.
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "SIMPLE_BROWSER_WEB_PROXY_FAILED",
            &[],
        )?;
    }
    Ok(0)
}

fn is_help_browser(state: &LuaState) -> LuaResult<bool> {
    let Some(id) =
        crate::lua_api::methods::extract_frame_id(state, crate::lua_bridge::stack_val(state, 1))
    else {
        return Ok(false);
    };
    let sim = crate::lua_api::methods::borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.name.as_deref() == Some("HelpBrowser")))
}
