//! Track 3 sub-item 2: frozen slot vector + `_G_live`-aware read path.
//!
//! Populates a `Box<[Val]>` at bootstrap (after `register_globals` and
//! after the optional `freeze_globals_with_live_shadow`) by walking the
//! Track 1 whitelist and resolving each name's current value from `_G`.
//! The vector's index layout is fixed by the ABI design in
//! `docs/wiki/design/track-3-global-slot-abi.md`:
//!
//!   - slot 0              → `_G`
//!   - slots 1..=35        → [`HOT_GLOBALS`] (35 entries)
//!   - slots 36..=132      → [`HOT_NAMESPACES`] (97 entries)
//!
//! Total slot count in ABI v1: `1 + HOT_GLOBALS.len() + HOT_NAMESPACES.len()`
//! (= 133 for `WHITELIST_VERSION == 1`).
//!
//! The read path [`read_slot`] checks `_G_live` first. In the common
//! case (shadow empty — true through the whole freeze-disabled bootstrap
//! and through most addon loads when freeze *is* enabled), the check is
//! `array_len() == 0 && hash_size() == 0` on the shadow table, then the
//! frozen slot value is returned directly. When the shadow has entries,
//! fall back to a hashed `_G_live.name` lookup — if that's non-nil, the
//! addon-author override wins; otherwise the frozen slot value is returned.
//!
//! This module stands up the populator + read path so later Track 3
//! sub-items can build on it:
//!
//!   - Sub-item 3 will teach the rilua compiler to rewrite
//!     `GETGLOBAL <name>` → `GETGLOBAL_SLOT <idx>` for whitelisted
//!     names and have the VM dispatch through [`read_slot`].
//!   - Sub-item 4 bumps the bytecode cache key on
//!     [`WHITELIST_VERSION`] so stale slot indexes cannot interpret
//!     against a new whitelist.
//!   - Sub-item 5 adds parity tests and a startup perf comparison.

use crate::lua_api::hot_literals::{HOT_GLOBALS, HOT_NAMESPACES, WHITELIST_VERSION};
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;

/// Registry key for the `_G_live` shadow table installed by
/// `freeze_globals_with_live_shadow`. Mirrors the constant declared
/// in `env_init::freeze_globals` (kept private there).
pub const G_LIVE_REGISTRY_KEY: &[u8] = b"__rilua_g_live";
/// Total slot count in the current ABI. Ties directly to
/// [`WHITELIST_VERSION`] so bumping the version + the whitelist
/// entries is a single coordinated change.
pub const SLOT_COUNT: usize = 1 + HOT_GLOBALS.len() + HOT_NAMESPACES.len();

pub fn tracks_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    HOT_GLOBALS.contains(&bytes) || HOT_NAMESPACES.contains(&bytes)
}

pub fn refresh_installed_slots_for_name(state: &mut LuaState, name: &str) {
    if !tracks_name(name) {
        return;
    }
    let Some(app) = state.app_data_mut::<crate::lua_api::env::WowLuaAppData>() else {
        return;
    };
    if app.global_slots.is_none() {
        return;
    }
    let slots = install(state);
    let app = state
        .app_data_mut::<crate::lua_api::env::WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app.global_slots = Some(slots);
}

/// The populated slot vector, owned by the wow-ui-sim app-data.
///
/// Built once during bootstrap by [`install`] and stashed on
/// `WowLuaAppData.global_slots`. The `GcRef<...>` values inside each
/// `Val::Table` reference tables that are already pinned by bootstrap
/// (frozen `_G` or namespace tables reachable from it), so the slot
/// vector stays valid for the life of the VM without additional rooting.
#[derive(Clone)]
pub struct GlobalSlotTable {
    values: Box<[Val]>,
    /// Pre-interned key per slot. Slot 0 stores the real `_G` key so
    /// rilua's slot opcode can still fall back through custom closure
    /// environments; the wow-ui-sim read path short-circuits on `idx == 0`.
    #[cfg(any(test, debug_assertions, feature = "test-support"))]
    pub name_keys: Box<[GcRef<LuaString>]>,
    /// Pre-interned `"__rilua_g_live"` registry key. Cached once so the
    /// read path never calls `intern_string_static` (which needs `&mut`).
    #[cfg(any(test, debug_assertions, feature = "test-support"))]
    pub g_live_key: GcRef<LuaString>,
    /// Whitelist version the slot indexes were computed against.
    /// Sub-item 4 wires this into the bytecode cache key so stale
    /// cached ops can't interpret against a newer version.
    version: u32,
}

impl GlobalSlotTable {
    /// Current slot count. Always equals [`SLOT_COUNT`] for the
    /// version this table was built against.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whitelist version the slot indexes were computed against.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Raw slot read (no `_G_live` shadow check). Intended for the
    /// future `GETGLOBAL_SLOT` opcode dispatch when the compiler has
    /// already proven the shadow is empty, or when measurement tooling
    /// wants the frozen value.
    pub fn raw(&self, idx: usize) -> Val {
        self.values[idx]
    }
}

/// Walk the whitelist against the current `_G` table and populate a
/// fresh [`GlobalSlotTable`]. Safe to call multiple times — each call
/// re-resolves against whatever `_G` currently points at (though
/// post-freeze the values are fixed, so repeat calls should produce
/// identical results).
///
/// The resolution is intentionally cheap: `Table::get_str` against
/// the frozen `_G` is an O(1) hashed lookup, but it happens exactly
/// once per slot at bootstrap, not per access. Nil entries (names in
/// the whitelist that don't exist in `_G`) are stored as `Val::Nil`
/// — the slot read path will then fall back to the `_G_live`-aware
/// path which gives the addon-author-defined value if any.
pub fn install(state: &mut LuaState) -> GlobalSlotTable {
    let mut values: Vec<Val> = Vec::with_capacity(SLOT_COUNT);
    let mut name_keys: Vec<GcRef<LuaString>> = Vec::with_capacity(SLOT_COUNT);

    // Pre-intern the `_G_live` registry key so the read path can look
    // up the shadow without needing `&mut state`.
    let g_live_key = state.gc.intern_string_static(G_LIVE_REGISTRY_KEY);

    let g_key = state.gc.intern_string_static(b"_G");

    // Slot 0: `_G` itself. The VM exposes the global table as a
    // `GcRef<Table>` on `state.global`; wrap it as `Val::Table`.
    values.push(Val::Table(state.global));
    name_keys.push(g_key);

    // Slots for HOT_GLOBALS then HOT_NAMESPACES, in the whitelist
    // order. Each resolves `_G[name]` via `intern_string_static` +
    // `get_str` — one-shot cost per bootstrap.
    let global_ref = state.global;
    for &name_bytes in HOT_GLOBALS.iter().chain(HOT_NAMESPACES.iter()) {
        let key = state.gc.intern_string_static(name_bytes);
        let val = state
            .gc
            .tables
            .get(global_ref)
            .map(|g| g.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        values.push(val);
        name_keys.push(key);
    }

    debug_assert_eq!(values.len(), SLOT_COUNT);
    debug_assert_eq!(name_keys.len(), SLOT_COUNT);
    state.install_global_slots(
        values.clone().into_boxed_slice(),
        name_keys.clone().into_boxed_slice(),
        Some(g_live_key),
    );
    GlobalSlotTable {
        values: values.into_boxed_slice(),
        #[cfg(any(test, debug_assertions, feature = "test-support"))]
        name_keys: name_keys.into_boxed_slice(),
        #[cfg(any(test, debug_assertions, feature = "test-support"))]
        g_live_key,
        version: WHITELIST_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_count_matches_whitelist_size() {
        assert_eq!(SLOT_COUNT, 1 + HOT_GLOBALS.len() + HOT_NAMESPACES.len());
        assert!(SLOT_COUNT >= 133, "ABI v1 has at least 133 slots");
    }
}
