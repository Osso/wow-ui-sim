//! Per-frame debug field table helpers.

use rilua::Val;
use rilua::vm::state::LuaState;

use super::frame_ref;

/// Return the frame table used for normal per-frame Lua fields.
pub fn get_or_create_frame_fields(state: &mut LuaState, frame_id: u64) -> Val {
    frame_ref(state, frame_id).unwrap_or(Val::Nil)
}
