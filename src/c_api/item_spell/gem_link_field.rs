//! What a gem field of an item link holds.
//!
//! INFERRED: the Wrath link holds the gem's enchantment ID; the later clients hold
//! the gem item ID. See `docs/specs/item-attachments.md`.

use crate::lua_api::state::SimState;
#[cfg(feature = "client-wrath")]
use sim_data_profile::gem_enchantments::{ENCHANTMENT_GEMS, GEM_ENCHANTMENTS};

#[cfg(feature = "client-wrath")]
fn paired_id(pairs: &[(u32, u32)], id: u32) -> Option<u32> {
    let index = pairs.binary_search_by_key(&id, |pair| pair.0).ok()?;
    Some(pairs[index].1)
}

/// Can the item go into a socket?
#[cfg(feature = "client-wrath")]
pub(crate) fn is_gem_item(_sim: &SimState, item: u32) -> bool {
    gem_enchantment(item).is_some()
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn is_gem_item(sim: &SimState, item: u32) -> bool {
    const GEM_CLASS: u8 = 3;
    sim.item_kind(item)
        .is_some_and(|kind| kind.class == GEM_CLASS)
}

/// Enchantment of a gem item; `None` if the item is not a Wrath gem.
#[cfg(feature = "client-wrath")]
fn gem_enchantment(gem_item: u32) -> Option<u32> {
    paired_id(GEM_ENCHANTMENTS, gem_item)
}

#[cfg(feature = "client-wrath")]
pub(super) fn field_from_gem_item(gem_item: u32) -> u32 {
    gem_enchantment(gem_item).unwrap_or(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn field_from_gem_item(gem_item: u32) -> u32 {
    gem_item
}

#[cfg(feature = "client-wrath")]
pub(super) fn gem_item_from_field(field: u32) -> u32 {
    paired_id(ENCHANTMENT_GEMS, field).unwrap_or(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn gem_item_from_field(field: u32) -> u32 {
    field
}
