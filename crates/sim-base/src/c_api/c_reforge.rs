//! Mists reforging: part of one secondary stat moves to a stat the item lacks.
//! The stats of an item are supplied; the reforge rows are `ItemReforge`
//! 5.5.4.70268 (`docs/specs/mists-reforging.md`). Clients name a reforge by its
//! 0-based option index; the model stores the row ID.

use super::item_location::ItemSlot;
use super::item_spell::item_equip::find_identity_slot;
use crate::lua_api::state::SimState;
use std::collections::HashMap;

#[derive(Default)]
pub struct ReforgeState {
    /// Supplied `(stat, value)` pairs per item ID, in supply order.
    pub supplied: HashMap<u32, Vec<(u8, u32)>>,
    /// Reforge row per owned item identity.
    pub applied: HashMap<u64, u32>,
    pub selected: Option<u64>,
    pub open: bool,
}

/// Where the item in the reforge slot is now.
pub fn selected_slot(sim: &SimState) -> Option<ItemSlot> {
    find_identity_slot(sim, sim.reforge.selected?)
}
