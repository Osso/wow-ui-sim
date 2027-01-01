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
pub use sim_base::lua_api::global_slots::GlobalSlotTable;

/// First slot reserved for [`HOT_GLOBALS`] entries. Slot
/// `GLOBALS_BASE + i` is `HOT_GLOBALS[i]`.
pub const GLOBALS_BASE: usize = 1;

/// First slot reserved for [`HOT_NAMESPACES`] entries. Slot
/// `NAMESPACES_BASE + i` is `HOT_NAMESPACES[i]`.
pub const NAMESPACES_BASE: usize = GLOBALS_BASE + HOT_GLOBALS.len();

/// Public report of slot-vector coverage after bootstrap.
///
/// Sub-item 3 (compiler emission of `GETGLOBAL_SLOT`) has not landed,
/// so wall-time fast-path comparison is not yet measurable. The
/// coverage count is the actionable proxy: how many whitelist slots
/// resolved to a non-nil value (and therefore would hit the fast path
/// today) versus how many fall back to the `_G_live` slow path.
#[derive(Clone, Debug)]
pub struct SlotCoverageReport {
    pub version: u32,
    pub slot_count: usize,
    pub populated_total: usize,
    pub globals_total: usize,
    pub populated_globals: usize,
    pub namespaces_total: usize,
    pub populated_namespaces: usize,
    pub unpopulated_globals: Vec<String>,
    pub unpopulated_namespaces: Vec<String>,
}

pub struct CategoryPartition {
    pub populated_count: usize,
    pub unpopulated_names: Vec<String>,
}

pub fn partition_category(
    slots: &GlobalSlotTable,
    names: &[&[u8]],
    base_idx: usize,
) -> CategoryPartition {
    let mut partition = CategoryPartition {
        populated_count: 0,
        unpopulated_names: Vec::new(),
    };
    for (i, &name_bytes) in names.iter().enumerate() {
        if slots.raw(base_idx + i) == rilua::Val::Nil {
            partition
                .unpopulated_names
                .push(String::from_utf8_lossy(name_bytes).into_owned());
        } else {
            partition.populated_count += 1;
        }
    }
    partition
}
