pub use sim_base::lua_api::hot_literals::FRAME_METHOD_SET_TEXT;
pub use sim_base::lua_api::hot_literals::HOT_GLOBALS;
pub use sim_base::lua_api::hot_literals::HOT_METATABLE_KEYS;
pub use sim_base::lua_api::hot_literals::HOT_NAMESPACES;
pub use sim_base::lua_api::hot_literals::HotLiteralHandles;
pub use sim_base::lua_api::hot_literals::TEMPLATE_GLOBAL_METHOD_HANDLER;
pub(crate) use sim_base::lua_api::hot_literals::hot_metatable_key;
// ── Frame method / property keys ──────────────────────────────────────────
//
// The most-called method names on FrameRef userdata during startup.
// Sourced from grep over `define_methods!` call sites plus the set of
// method names the XML loader synthesizes for setters (SetXxx) and
// getters (GetXxx) on every frame it instantiates.

pub const HOT_FRAME_METHODS: &[&[u8]] = &[
    // Identity / lifecycle.
    b"GetName",
    b"GetObjectType",
    b"IsObjectType",
    b"GetID",
    b"SetID",
    b"Hide",
    b"Show",
    b"IsShown",
    b"IsVisible",
    b"SetShown",
    // Layout / geometry.
    b"SetPoint",
    b"SetAllPoints",
    b"ClearAllPoints",
    b"GetPoint",
    b"GetNumPoints",
    b"SetWidth",
    b"SetHeight",
    b"GetWidth",
    b"GetHeight",
    b"SetSize",
    b"GetSize",
    b"GetRect",
    b"GetScaledRect",
    b"GetLeft",
    b"GetRight",
    b"GetTop",
    b"GetBottom",
    b"GetCenter",
    b"SetScale",
    b"GetScale",
    b"SetFrameStrata",
    b"GetFrameStrata",
    b"SetFrameLevel",
    b"GetFrameLevel",
    // Script dispatch.
    b"SetScript",
    b"GetScript",
    b"HookScript",
    b"RegisterEvent",
    b"UnregisterEvent",
    b"UnregisterAllEvents",
    b"IsEventRegistered",
    b"RegisterForDrag",
    b"RegisterForClicks",
    // Parent / children.
    b"GetParent",
    b"SetParent",
    b"GetChildren",
    b"GetNumChildren",
    b"GetRegions",
    b"GetNumRegions",
    // Attributes.
    b"SetAttribute",
    b"GetAttribute",
    // Visuals.
    b"SetAlpha",
    b"GetAlpha",
    FRAME_METHOD_SET_TEXT.as_bytes(),
    b"GetText",
    b"SetFont",
    b"SetFontObject",
    b"GetFontObject",
    b"SetTexture",
    b"GetTexture",
    b"SetAtlas",
    b"GetAtlas",
    b"SetTexCoord",
    b"SetVertexColor",
    b"SetColorTexture",
    b"SetDesaturated",
    b"SetDrawLayer",
    b"GetDrawLayer",
    b"CreateTexture",
    b"CreateFontString",
    b"CreateLine",
    b"CreateAnimationGroup",
];

// ── Loader / compiler sentinels ───────────────────────────────────────────
//
// Chunk-name prefixes and registry tags the XML loader / template chain
// and secure-env bootstrap pass to `load_template` and friends. These are
// intern-cache hot because every template install synthesises one and
// compares against prior registrations.

// Individual `&str` constants for the chunk tags passed to `load_template`.
// Exposed as a single source of truth: [`HOT_LOADER_SENTINELS`] references
// these via `.as_bytes()`, and the template-chain builders import them by
// name so there's no risk of a call-site literal drifting from the
// whitelist entry.

pub const TEMPLATE_INLINE_FUNCTION_NOARGS: &str = "template-inline-function-noargs";
pub const TEMPLATE_INLINE_FUNCTION_SELF_ID: &str = "template-inline-function-self-id";
pub const TEMPLATE_INLINE_FUNCTION_EVENT_VARARGS: &str = "template-inline-function-event-varargs";
pub const TEMPLATE_INLINE_FUNCTION_BUTTON: &str = "template-inline-function-button";
pub const TEMPLATE_INLINE_FUNCTION_ELAPSED: &str = "template-inline-function-elapsed";
pub const TEMPLATE_INLINE_FUNCTION_SELF_STRING: &str = "template-inline-function-self-string";
pub const TEMPLATE_INLINE_FUNCTION_STRING_ARG: &str = "template-inline-function-string-arg";
pub const TEMPLATE_INLINE_FUNCTION_GLOBAL_ARG: &str = "template-inline-function-global-arg";
pub const TEMPLATE_INLINE_FUNCTION_TWO_GLOBAL_ARGS: &str =
    "template-inline-function-two-global-args";

pub const HOT_LOADER_SENTINELS: &[&[u8]] = &[
    b"getfenv",
    b"setfenv",
    b"MARK_SECURE_PROBE",
    b"from-secureenv",
    // Common `template-inline-*` chunk tags emitted by the template chain
    // builders. The full set is large and regenerated; the ten entries
    // below cover the highest-count handlers seen on `--no-addons` startup.
    TEMPLATE_INLINE_FUNCTION_NOARGS.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_SELF_ID.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_EVENT_VARARGS.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_BUTTON.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_ELAPSED.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_SELF_STRING.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_STRING_ARG.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_GLOBAL_ARG.as_bytes(),
    TEMPLATE_INLINE_FUNCTION_TWO_GLOBAL_ARGS.as_bytes(),
    TEMPLATE_GLOBAL_METHOD_HANDLER.as_bytes(),
];

// ── Registry (Track 1 sub-item 2) ────────────────────────────────────────

use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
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
    #[cfg(test)]
    pub use sim_base::lua_api::hot_literals::metatable_idx::RILUA_FRAME_MT;
    #[cfg(test)]
    pub use sim_base::lua_api::hot_literals::metatable_idx::RILUA_FRAME_REFS;
    /// Position of `b"__index"` in [`super::HOT_METATABLE_KEYS`].
    pub const INDEX: usize = 0;
    /// Position of `b"__newindex"` in [`super::HOT_METATABLE_KEYS`].
    pub const NEWINDEX: usize = 1;
    /// Position of `b"__tostring"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const TOSTRING: usize = 2;
    /// Position of `b"__gc"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const GC: usize = 3;
    /// Position of `b"__eq"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const EQ: usize = 4;
    /// Position of `b"__lt"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const LT: usize = 5;
    /// Position of `b"__le"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const LE: usize = 6;
    /// Position of `b"__add"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const ADD: usize = 7;
    /// Position of `b"__sub"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const SUB: usize = 8;
    /// Position of `b"__mul"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const MUL: usize = 9;
    /// Position of `b"__div"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const DIV: usize = 10;
    /// Position of `b"__mod"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const MOD: usize = 11;
    /// Position of `b"__pow"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const POW: usize = 12;
    /// Position of `b"__unm"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const UNM: usize = 13;
    /// Position of `b"__concat"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const CONCAT: usize = 14;
    /// Position of `b"__len"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const LEN: usize = 15;
    /// Position of `b"__call"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const CALL: usize = 16;
    /// Position of `b"__metatable"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const METATABLE: usize = 17;
    /// Position of `b"__sim_print"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const SIM_PRINT: usize = 20;
    /// Position of `b"__secureenv"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const SECUREENV: usize = 21;
    /// Position of `b"__cvars"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const CVARS: usize = 22;
    /// Position of `b"__original_string_format"` in [`super::HOT_METATABLE_KEYS`].
    #[cfg(test)]
    pub const ORIGINAL_STRING_FORMAT: usize = 23;
}

/// Index constants into [`HOT_FRAME_METHODS`]. Grows as builder call
/// sites hardcode a method name and opt into the named constant.
#[cfg(test)]
pub mod frame_method_idx {
    /// Position of `b"SetText"` in [`super::HOT_FRAME_METHODS`].
    pub const SET_TEXT: usize = 53;
}

/// Index constants into [`HOT_LOADER_SENTINELS`]. First four entries are
/// non-template helpers (`getfenv`, `setfenv`, `MARK_SECURE_PROBE`,
/// `from-secureenv`), so the template-inline-* indices start at 4.
#[cfg(test)]
pub mod loader_sentinel_idx {
    pub const TEMPLATE_INLINE_FUNCTION_NOARGS: usize = 4;
    pub const TEMPLATE_INLINE_FUNCTION_SELF_ID: usize = 5;
    pub const TEMPLATE_INLINE_FUNCTION_EVENT_VARARGS: usize = 6;
    pub const TEMPLATE_INLINE_FUNCTION_BUTTON: usize = 7;
    pub const TEMPLATE_INLINE_FUNCTION_ELAPSED: usize = 8;
    pub const TEMPLATE_INLINE_FUNCTION_SELF_STRING: usize = 9;
    pub const TEMPLATE_INLINE_FUNCTION_STRING_ARG: usize = 10;
    pub const TEMPLATE_INLINE_FUNCTION_GLOBAL_ARG: usize = 11;
    pub const TEMPLATE_INLINE_FUNCTION_TWO_GLOBAL_ARGS: usize = 12;
    pub const TEMPLATE_GLOBAL_METHOD_HANDLER: usize = 13;
}

/// Owns the pre-intern step during VM bootstrap. Call [`install`] once
/// before any addon load so the subsequent hot paths (sub-item 3) find
/// every whitelisted literal already in rilua's static intern cache.
pub struct HotLiteralRegistry;

impl HotLiteralRegistry {
    /// Pre-intern every entry in the whitelist via
    /// `state.gc.intern_string_static(&'static [u8])`. Returns a
    /// [`HotLiteralHandles`] populated with the resulting handles in the
    /// same order as each category slice.
    pub fn install(state: &mut LuaState) -> HotLiteralHandles {
        let globals = Self::intern_all(state, HOT_GLOBALS);
        let namespaces = Self::intern_all(state, HOT_NAMESPACES);
        let frame_methods = Self::intern_all(state, HOT_FRAME_METHODS);
        let metatable_keys = Self::intern_all(state, HOT_METATABLE_KEYS);
        let loader_sentinels = Self::intern_all(state, HOT_LOADER_SENTINELS);
        // The interner owns the roots; only tests inspect these handle arrays.
        #[cfg(not(any(test, debug_assertions, feature = "test-support")))]
        drop((globals, namespaces, frame_methods, loader_sentinels));
        HotLiteralHandles {
            #[cfg(any(test, debug_assertions, feature = "test-support"))]
            globals,
            #[cfg(any(test, debug_assertions, feature = "test-support"))]
            namespaces,
            #[cfg(any(test, debug_assertions, feature = "test-support"))]
            frame_methods,
            metatable_keys,
            #[cfg(any(test, debug_assertions, feature = "test-support"))]
            loader_sentinels,
        }
    }

    fn intern_all(state: &mut LuaState, slice: &[&'static [u8]]) -> Box<[GcRef<LuaString>]> {
        slice
            .iter()
            .map(|entry| state.gc.intern_string_static(entry))
            .collect()
    }
}

#[cfg(test)]
#[path = "hot_literals_tests.rs"]
mod tests;
