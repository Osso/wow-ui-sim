//! VERIFIED: pr46-49-decomp-answers.md, R88ba ba1-ba4 (Retail 12.1.5).
//! No arguments; one non-nil Boolean. The native CVar callback publishes the status event.
//! INFERRED: the image's feature-policy byte is represented by the constant below.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn cvar_set_callback(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "SOCIAL_UI_SYSTEM_STATUS_UPDATED", &[])
}
