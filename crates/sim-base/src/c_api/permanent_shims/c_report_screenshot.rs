//! The screenshot of a player report (`C_ReportSystem`).
//!
//! The simulator captures no world picture for a report. VERIFIED (clean-room answer 508-B):
//! `REPORT_SCREENSHOT_READY` comes only from a completed capture, and without a capture
//! `SetScreenshotPreviewTexture` leaves the texture as it is.

use crate::c_api::c_texture::is_texture;
use crate::lua_api::globals::real::usage_errors::usage_error;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "TakeReportScreenshot", request_capture)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetScreenshotPreviewTexture",
        set_preview_texture,
    )
}

fn request_capture(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn set_preview_texture(state: &mut LuaState) -> LuaResult<u32> {
    if !is_texture(state, stack_val(state, 1))? {
        return Err(usage_error(
            state,
            1,
            "bad argument #1 to 'SetScreenshotPreviewTexture' (Usage: C_ReportSystem.SetScreenshotPreviewTexture(textureObject))",
        ));
    }
    Ok(0)
}
