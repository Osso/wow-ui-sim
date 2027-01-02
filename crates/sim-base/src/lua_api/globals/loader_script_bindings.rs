//! Private loader helpers for XML script binding slots.
//!
//! These are not WoW API globals. The XML loader emits calls to them when it
//! needs to install intrinsic script bindings without going through the public
//! `SetScript` normal-binding path.

use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::methods::{registry_get, registry_set};
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};

/// The own argument of a generated chunk, then the helpers.
pub type XmlChunkArguments = [Val; 14];

/// The helpers that `shared_bootstrap.lua` defines.
const LUA_HELPERS: [&str; 4] = [
    "__wow_apply_xml_mixin",
    "__wow_resolve_xml_mixin",
    "__wow_xml_lookup_local",
    "__wow_xml_set_key_value",
];

/// The arguments of a generated chunk: its own argument, then the helpers in the order of
/// `loader::helpers::XML_HELPER_LOCALS`. No addon sees them.
pub fn xml_chunk_arguments(state: &mut LuaState, own: Val) -> LuaResult<XmlChunkArguments> {
    let [evaluate, accept, bind, global, store, mixin, missing, group] = state
        .app_data::<WowLuaAppData>()
        .and_then(|app| app.xml_helpers)
        .ok_or_else(|| runtime_error("XML chunk before the registration of its helpers"))?;
    let [apply, resolve, local, key_value] = LUA_HELPERS.map(|key| registry_get(state, key));
    let registry = Val::Table(state.registry);
    Ok([
        own, evaluate, accept, bind, global, store, mixin, missing, group, apply, resolve, local,
        key_value, registry,
    ])
}

/// Creates a helper of the generated chunks. The registry keeps it alive.
pub fn register_private(state: &mut LuaState, key: &'static str, function: RustFn) -> Val {
    let closure = rilua::vm::closure::RustClosure::new(function, key);
    let helper = Val::Function(
        state
            .gc
            .alloc_closure(rilua::vm::closure::Closure::Rust(closure)),
    );
    registry_set(state, key, helper);
    helper
}
