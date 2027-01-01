//! Private loader helpers for XML script binding slots.
//!
//! These are not WoW API globals. The XML loader emits calls to them when it
//! needs to install intrinsic script bindings without going through the public
//! `SetScript` normal-binding path.

use crate::lua_api::env::WowLuaAppData;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

/// The own argument of a generated chunk, then the helpers.
pub type XmlChunkArguments = [Val; 9];

/// The arguments of a generated chunk: its own argument, then the helpers in the order of
/// `loader::helpers::XML_HELPER_LOCALS`. No addon sees them.
pub fn xml_chunk_arguments(state: &LuaState, own: Val) -> LuaResult<XmlChunkArguments> {
    let [evaluate, accept, bind, global, store, mixin, missing, group] = state
        .app_data::<WowLuaAppData>()
        .and_then(|app| app.xml_helpers)
        .ok_or_else(|| runtime_error("XML chunk before the registration of its helpers"))?;
    Ok([
        own, evaluate, accept, bind, global, store, mixin, missing, group,
    ])
}
