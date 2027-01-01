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

use crate::lua_api::hot_literals::HOT_GLOBALS;
use crate::lua_api::hot_literals::HOT_NAMESPACES;
#[cfg(test)]
use crate::lua_api::hot_literals::WHITELIST_VERSION;
#[cfg(test)]
use rilua::Val;
#[cfg(test)]
use rilua::vm::gc::arena::GcRef;
#[cfg(test)]
use rilua::vm::state::LuaState;
#[cfg(test)]
use rilua::vm::string::LuaString;
#[cfg(test)]
use sim_base::lua_api::global_slots::G_LIVE_REGISTRY_KEY;
#[cfg(test)]
pub use sim_base::lua_api::global_slots::GlobalSlotTable;
#[cfg(test)]
pub use sim_base::lua_api::global_slots::SLOT_COUNT;
#[cfg(test)]
pub use sim_base::lua_api::global_slots::install;
pub use sim_loading::lua_api::global_slots::GLOBALS_BASE;
pub use sim_loading::lua_api::global_slots::NAMESPACES_BASE;
pub use sim_loading::lua_api::global_slots::SlotCoverageReport;
use sim_loading::lua_api::global_slots::partition_category;

/// Slot index for `_G` itself. Always 0 by ABI.
#[cfg(test)]
pub const SLOT_G: usize = 0;

/// Read a slot, honoring the `_G_live` shadow if it has any entries.
///
/// Walk:
///   1. Slot 0 (`_G`) bypasses the shadow — the frozen global table is
///      the shadow's `__index` target, so there's no override path.
///   2. If freeze never ran (`_G_live` absent), read the current root
///      `_G[name]` directly. Without a shadow table there is no stable
///      frozen view, and addon-created globals must stay visible to
///      slotted reads.
///   3. If `_G_live` exists but is empty, the frozen slot value is still
///      valid, so return it directly.
///   4. Otherwise look the slot's pre-interned name key up on the
///      shadow; return the override if non-nil, else the raw slot.
#[cfg(test)]
pub fn read_slot(state: &LuaState, slots: &GlobalSlotTable, idx: usize) -> Val {
    if idx == SLOT_G {
        return slots.raw(idx);
    }

    let key = slots.name_keys[idx];
    let Some(live_ref) = lookup_g_live(state, slots.g_live_key) else {
        return current_global_value(state, key);
    };
    let Some(live_table) = state.gc.tables.get(live_ref) else {
        return current_global_value(state, key);
    };
    if live_table.array_len() == 0 && live_table.hash_size() == 0 {
        return slots.raw(idx);
    }

    let live_val = live_table.get_str(key, &state.gc.string_arena);
    if live_val != Val::Nil {
        return live_val;
    }
    slots.raw(idx)
}

/// Look up the `_G_live` shadow table via the registry, using the
/// pre-interned key cached on [`GlobalSlotTable`]. Returns `None` if
/// the registry entry is absent or not a table (e.g. in unit tests that
/// skip `freeze_globals_with_live_shadow`).
#[cfg(test)]
fn lookup_g_live(
    state: &LuaState,
    g_live_key: GcRef<LuaString>,
) -> Option<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    let registry = state.gc.tables.get(state.registry)?;
    match registry.get_str(g_live_key, &state.gc.string_arena) {
        Val::Table(r) => Some(r),
        _ => None,
    }
}

#[cfg(test)]
fn current_global_value(state: &LuaState, key: GcRef<LuaString>) -> Val {
    state
        .gc
        .tables
        .get(state.global)
        .map(|global| global.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

/// Compute a [`SlotCoverageReport`] against a bootstrapped environment.
pub fn slot_coverage_report(env: &crate::lua_api::WowLuaEnv) -> SlotCoverageReport {
    use crate::lua_api::env::WowLuaAppData;
    use rilua::LuaApi;

    let lua = env.lua();
    let state = lua.state();
    let app = state
        .app_data::<WowLuaAppData>()
        .expect("WowLuaEnv app_data should exist after bootstrap");
    let slots = app
        .global_slots
        .as_ref()
        .expect("global_slots should be populated by bootstrap");

    let globals = partition_category(slots, HOT_GLOBALS, GLOBALS_BASE);
    let namespaces = partition_category(slots, HOT_NAMESPACES, NAMESPACES_BASE);

    // Slot 0 (`_G`) is always populated.
    let populated_total = 1 + globals.populated_count + namespaces.populated_count;

    SlotCoverageReport {
        version: slots.version(),
        slot_count: slots.len(),
        populated_total,
        globals_total: HOT_GLOBALS.len(),
        populated_globals: globals.populated_count,
        namespaces_total: HOT_NAMESPACES.len(),
        populated_namespaces: namespaces.populated_count,
        unpopulated_globals: globals.unpopulated_names,
        unpopulated_namespaces: namespaces.unpopulated_names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::env::WowLuaAppData;
    use rilua::{Lua, LuaApi, LuaApiMut};

    const TRACKED_FRAME_GLOBAL_CANDIDATES: &[&[u8]] = &[
        b"MainMenuBar",
        b"MainActionBar",
        b"SettingsPanel",
        b"PlayerSpellsFrame",
        b"QuestFrame",
        b"GossipFrame",
        b"MerchantFrame",
        b"CharacterFrame",
        b"FriendsFrame",
        b"LFGListFrame",
    ];

    fn tracked_global_idx(name: &[u8]) -> usize {
        HOT_GLOBALS
            .iter()
            .position(|&candidate| candidate == name)
            .map(|i| GLOBALS_BASE + i)
            .unwrap_or_else(|| panic!("{} is in HOT_GLOBALS", String::from_utf8_lossy(name)))
    }

    fn find_absent_tracked_frame_global(slots: &GlobalSlotTable) -> (&'static [u8], usize) {
        TRACKED_FRAME_GLOBAL_CANDIDATES
            .iter()
            .copied()
            .find_map(|name| {
                let idx = tracked_global_idx(name);
                (slots.raw(idx) == Val::Nil).then_some((name, idx))
            })
            .unwrap_or_else(|| {
                let names = TRACKED_FRAME_GLOBAL_CANDIDATES
                    .iter()
                    .map(|name| String::from_utf8_lossy(name).into_owned())
                    .collect::<Vec<_>>()
                    .join(", ");
                panic!("expected at least one absent tracked frame global, checked: {names}");
            })
    }

    #[test]
    fn slot_bases_match_abi_v1() {
        assert_eq!(SLOT_G, 0);
        assert_eq!(GLOBALS_BASE, 1);
        assert_eq!(NAMESPACES_BASE, 1 + HOT_GLOBALS.len());
    }

    #[test]
    fn install_populates_g_at_slot_zero() {
        let mut lua = Lua::new().expect("fresh rilua VM");
        let slots = install(lua.state_mut());
        assert_eq!(slots.len(), SLOT_COUNT);
        assert_eq!(slots.version(), WHITELIST_VERSION);
        match slots.raw(SLOT_G) {
            Val::Table(r) => assert_eq!(r, lua.state().global),
            other => panic!("expected Val::Table(_G), got {other:?}"),
        }
    }

    #[test]
    fn bootstrap_populates_global_slots_on_app_data() {
        let env = WowLuaEnv::new().expect("fresh wow lua env");
        let lua = env.lua.borrow();
        let app = lua
            .state()
            .app_data::<WowLuaAppData>()
            .expect("app data present");
        let slots = app
            .global_slots
            .as_ref()
            .expect("global_slots populated by bootstrap");
        assert_eq!(slots.len(), SLOT_COUNT);
        assert_eq!(slots.version(), WHITELIST_VERSION);
    }

    #[test]
    fn read_slot_returns_g_for_slot_zero() {
        let env = WowLuaEnv::new().expect("fresh wow lua env");
        let lua = env.lua.borrow();
        let state = lua.state();
        let app = state.app_data::<WowLuaAppData>().expect("app data");
        let slots = app.global_slots.as_ref().expect("global_slots");
        match read_slot(state, slots, SLOT_G) {
            Val::Table(r) => assert_eq!(r, state.global),
            other => panic!("expected _G table, got {other:?}"),
        }
    }

    #[test]
    fn read_slot_tracks_current_root_global_when_freeze_is_disabled() {
        let env = WowLuaEnv::new().expect("fresh wow lua env");
        let lua = env.lua.borrow();
        let state = lua.state();
        let app = state.app_data::<WowLuaAppData>().expect("app data");
        let slots = app.global_slots.as_ref().expect("global_slots");
        let (tracked_name, tracked_idx) = find_absent_tracked_frame_global(slots);
        assert_eq!(slots.raw(tracked_idx), Val::Nil);
        let tracked_name = String::from_utf8_lossy(tracked_name).into_owned();

        drop(lua);
        env.exec(&format!(r#"_G.{tracked_name} = true"#))
            .expect("write live _G value");

        let lua = env.lua.borrow();
        let state = lua.state();
        let app = state.app_data::<WowLuaAppData>().expect("app data");
        let slots = app.global_slots.as_ref().expect("global_slots");
        let value = read_slot(state, slots, tracked_idx);
        assert_eq!(value, Val::Bool(true));
    }

    #[test]
    fn read_slot_surfaces_shadow_entry_for_slot_that_was_nil_at_install() {
        // The current freeze gate (`env_init::freeze_globals`) rejects
        // writes to existing `_G` keys with "attempt to modify a frozen
        // table" — only keys that were MISSING at freeze time flow
        // through `__newindex` → `_G_live`. The slot read path must
        // surface that shadow entry, and this test pins that contract
        // without relying on the freeze pipeline (which requires
        // `WOW_SIM_FREEZE_GLOBALS=1` + a full bootstrap).
        //
        // Build the scenario by hand on a fresh rilua VM:
        //   1. Install slots against an empty `_G` — `Mixin` resolves to
        //      `Val::Nil` in the slot vector.
        //   2. Alloc a `_G_live` table, register it under
        //      `__rilua_g_live`, and raw-set the `Mixin` key to a
        //      sentinel value on the shadow.
        //   3. Read the slot. Expect the sentinel — the shadow-lookup
        //      branch of `read_slot`.
        use rilua::vm::table::Table;

        let mut lua = Lua::new().expect("fresh rilua VM");
        let state = lua.state_mut();
        let slots = install(state);
        let mixin_idx = HOT_GLOBALS
            .iter()
            .position(|&name| name == b"Mixin")
            .map(|i| GLOBALS_BASE + i)
            .expect("Mixin is in HOT_GLOBALS");
        assert_eq!(
            slots.raw(mixin_idx),
            Val::Nil,
            "Mixin should be Nil in slot vector before any addon load"
        );

        let live_ref = state.gc.alloc_table(Table::new());
        let live_key = state.gc.intern_string_static(G_LIVE_REGISTRY_KEY);
        let mixin_key = state.gc.intern_string_static(b"Mixin");
        let sentinel = state.gc.intern_string_static(b"shadow-sentinel");
        let registry_ref = state.registry;
        let strings_ptr: *const _ = &state.gc.string_arena;
        if let Some(live_table) = state.gc.tables.get_mut(live_ref) {
            // SAFETY: immutable borrow of `string_arena` while we hold
            // a mutable borrow of the live table. No arena mutation
            // happens through this borrow — it's only used for hashing
            // the string key during `raw_set`.
            let strings = unsafe { &*strings_ptr };
            let _ = live_table.raw_set(Val::Str(mixin_key), Val::Str(sentinel), strings);
        }
        if let Some(reg_table) = state.gc.tables.get_mut(registry_ref) {
            let strings = unsafe { &*strings_ptr };
            let _ = reg_table.raw_set(Val::Str(live_key), Val::Table(live_ref), strings);
        }

        match read_slot(state, &slots, mixin_idx) {
            Val::Str(s_ref) => {
                let s = state.gc.string_arena.get(s_ref).expect("live string");
                assert_eq!(s.data(), b"shadow-sentinel");
            }
            other => panic!("expected shadow sentinel, got {other:?}"),
        }
    }

    #[test]
    fn tracked_named_frame_refreshes_slot_when_g_live_is_present_but_empty() {
        use rilua::vm::table::Table;

        let env = WowLuaEnv::new().expect("fresh wow lua env");
        let tracked_name = {
            let lua = env.lua.borrow();
            let state = lua.state();
            let app = state.app_data::<WowLuaAppData>().expect("app data");
            let slots = app.global_slots.as_ref().expect("global slots");
            let (tracked_name, tracked_idx) = find_absent_tracked_frame_global(slots);
            assert_eq!(slots.raw(tracked_idx), Val::Nil);
            String::from_utf8_lossy(tracked_name).into_owned()
        };
        {
            let mut lua = env.lua.borrow_mut();
            let state = lua.state_mut();

            let live_ref = state.gc.alloc_table(Table::new());
            let live_key = state.gc.intern_string_static(G_LIVE_REGISTRY_KEY);
            let registry_ref = state.registry;
            let strings_ptr: *const _ = &state.gc.string_arena;
            if let Some(reg_table) = state.gc.tables.get_mut(registry_ref) {
                // SAFETY: immutable borrow of `string_arena` while the
                // registry table is mutably borrowed for raw_set only.
                let strings = unsafe { &*strings_ptr };
                let _ = reg_table.raw_set(Val::Str(live_key), Val::Table(live_ref), strings);
            }
        }

        env.exec(&format!(
            r#"CreateFrame("Frame", "{tracked_name}", UIParent)"#
        ))
        .expect("create tracked named frame");

        let lua = env.lua.borrow();
        let state = lua.state();
        let app = state.app_data::<WowLuaAppData>().expect("app data");
        let slots = app.global_slots.as_ref().expect("global slots");
        let tracked_idx = tracked_global_idx(tracked_name.as_bytes());
        match slots.raw(tracked_idx) {
            Val::Table(_) => {}
            other => panic!("expected refreshed {tracked_name} slot, got {other:?}"),
        }
    }
}
