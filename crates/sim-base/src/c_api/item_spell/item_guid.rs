//! `C_Item` GUID queries and script item locks over the bag-item model.
//!
//! The simulator issues bag item GUIDs as `Item-<bag>-<slot>-<itemID>`
//! (`C_Item.GetItemGUID`). A GUID resolves only while that bag slot still
//! holds the same item. A worn item has the GUID that a host supplied, or the token
//! `Item-Owned-<identity>`. The text of a native item GUID is not modeled.

use super::item_equip::ensure_identity;
use super::item_equip::owned_tooltip_guid;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_guid_for_bag_slot;
use crate::lua_api::SimState;

/// The GUID of the item in `place`.
pub fn item_guid_at(sim: &mut SimState, place: ItemSlot) -> Option<String> {
    let item_id = place.item_id(sim)?;
    match place {
        ItemSlot::Bag(bag, slot) => Some(item_guid_for_bag_slot(bag, slot, item_id)),
        ItemSlot::Equipment(slot) => match sim.equipped_item_tooltip_guids.get(&slot) {
            Some(supplied) => Some(supplied.clone()),
            None => ensure_identity(sim, place).map(owned_tooltip_guid),
        },
    }
}

/// The worn item whose GUID the host supplied.
pub fn supplied_guid_place(sim: &SimState, guid: &str) -> Option<ItemSlot> {
    let mut supplied = sim.equipped_item_tooltip_guids.iter();
    let (&slot, _) = supplied.find(|(_, supplied)| *supplied == guid)?;
    Some(ItemSlot::Equipment(slot))
}

/// The identity of the worn item whose GUID the host supplied.
pub fn supplied_guid_identity(sim: &mut SimState, guid: &str) -> Option<u64> {
    let place = supplied_guid_place(sim, guid)?;
    ensure_identity(sim, place)
}
