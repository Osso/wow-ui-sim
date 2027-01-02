pub use sim_base::lua_api::hot_literals::DEBUG_TABLE_KEY;
pub use sim_base::lua_api::hot_literals::FRAME_METHOD_SET_TEXT;
pub use sim_base::lua_api::hot_literals::HOT_GLOBALS;
pub use sim_base::lua_api::hot_literals::HOT_METATABLE_KEYS;
pub use sim_base::lua_api::hot_literals::HOT_NAMESPACES;
pub use sim_base::lua_api::hot_literals::HotLiteralHandles;
pub use sim_base::lua_api::hot_literals::METATABLE_ADD;
pub use sim_base::lua_api::hot_literals::METATABLE_CALL;
pub use sim_base::lua_api::hot_literals::METATABLE_CONCAT;
pub use sim_base::lua_api::hot_literals::METATABLE_DIV;
pub use sim_base::lua_api::hot_literals::METATABLE_EQ;
pub use sim_base::lua_api::hot_literals::METATABLE_GC;
pub use sim_base::lua_api::hot_literals::METATABLE_INDEX;
pub use sim_base::lua_api::hot_literals::METATABLE_LE;
pub use sim_base::lua_api::hot_literals::METATABLE_LEN;
pub use sim_base::lua_api::hot_literals::METATABLE_LT;
pub use sim_base::lua_api::hot_literals::METATABLE_METATABLE;
pub use sim_base::lua_api::hot_literals::METATABLE_MOD;
pub use sim_base::lua_api::hot_literals::METATABLE_MUL;
pub use sim_base::lua_api::hot_literals::METATABLE_NEWINDEX;
pub use sim_base::lua_api::hot_literals::METATABLE_POW;
pub use sim_base::lua_api::hot_literals::METATABLE_SUB;
pub use sim_base::lua_api::hot_literals::METATABLE_TOSTRING;
pub use sim_base::lua_api::hot_literals::METATABLE_UNM;
pub use sim_base::lua_api::hot_literals::REGISTRY_CVARS;
pub use sim_base::lua_api::hot_literals::REGISTRY_ORIGINAL_STRING_FORMAT;
pub use sim_base::lua_api::hot_literals::REGISTRY_RILUA_FRAME_MT;
pub use sim_base::lua_api::hot_literals::REGISTRY_RILUA_FRAME_REFS;
pub use sim_base::lua_api::hot_literals::REGISTRY_SECUREENV;
pub use sim_base::lua_api::hot_literals::REGISTRY_SIM_PRINT;
pub use sim_base::lua_api::hot_literals::TEMPLATE_GLOBAL_METHOD_HANDLER;
pub use sim_base::lua_api::hot_literals::WHITELIST_VERSION;
#[cfg(test)]
pub(crate) use sim_base::lua_api::hot_literals::hot_metatable_key;
pub use sim_system::lua_api::hot_literals::HOT_FRAME_METHODS;
pub use sim_system::lua_api::hot_literals::HOT_LOADER_SENTINELS;
pub use sim_system::lua_api::hot_literals::HotLiteralRegistry;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_BUTTON;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_ELAPSED;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_EVENT_VARARGS;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_GLOBAL_ARG;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_NOARGS;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_SELF_ID;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_SELF_STRING;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_STRING_ARG;
pub use sim_system::lua_api::hot_literals::TEMPLATE_INLINE_FUNCTION_TWO_GLOBAL_ARGS;
/// Total count of whitelisted literals, sum of all category slices.
#[cfg(test)]
pub const HOT_LITERAL_COUNT: usize = HOT_GLOBALS.len()
    + HOT_NAMESPACES.len()
    + HOT_FRAME_METHODS.len()
    + HOT_METATABLE_KEYS.len()
    + HOT_LOADER_SENTINELS.len();

// ── Registry (Track 1 sub-item 2) ────────────────────────────────────────

#[cfg(test)]
use rilua::vm::gc::arena::GcRef;
#[cfg(test)]
use rilua::vm::string::LuaString;

// ── Named accessors (Track 1 sub-item 3 foothold) ─────────────────────────
//
// Index constants for the entries that already have hot-path consumers in
// the current codebase. New conversions add entries here so the call sites
// stay symbolic (`handles.metatable_key(idx::RILUA_FRAME_MT)`) instead of
// relying on raw `intern_string_static(b"...")` calls.

/// Index constants into [`HOT_METATABLE_KEYS`]. Kept in lockstep with the
/// slice order — adding or reordering entries there requires updating
/// these and bumping [`WHITELIST_VERSION`].
pub mod metatable_idx {
    pub use sim_base::lua_api::hot_literals::metatable_idx::RILUA_FRAME_MT;
    pub use sim_base::lua_api::hot_literals::metatable_idx::RILUA_FRAME_REFS;
    pub use sim_system::lua_api::hot_literals::metatable_idx::INDEX;
    pub use sim_system::lua_api::hot_literals::metatable_idx::NEWINDEX;
}

#[cfg(test)]
#[path = "hot_literals_tests.rs"]
mod tests;
