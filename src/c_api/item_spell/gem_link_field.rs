//! What a gem field of an item link holds.
//!
//! INFERRED: the Wrath link holds the gem's enchantment ID; the later clients hold
//! the gem item ID. See `docs/specs/item-attachments.md`.

use crate::lua_api::state::SimState;
#[cfg(feature = "client-wrath")]
use sim_data_profile::gem_enchantments::ENCHANTMENT_GEMS;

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
    crate::socket_texts::gem(gem_item).map(|gem| gem.enchantment)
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
    ENCHANTMENT_GEMS
        .binary_search_by_key(&field, |pair| pair.0)
        .map_or(0, |index| ENCHANTMENT_GEMS[index].1)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn gem_item_from_field(field: u32) -> u32 {
    field
}
