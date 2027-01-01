use super::ItemIdentity;
use super::model::owned_comparison_level;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::find_identity_slot;
use crate::lua_api::state::SimState;
use sim_inventory::BagItem;

pub const CARRIED_BAGS: std::ops::RangeInclusive<i32> = 0..=4;

pub fn bag_place(sim: &SimState, shown: &ItemIdentity) -> Option<(i32, i32)> {
    match shown {
        ItemIdentity::Guid { bag, slot, .. } => Some((*bag, *slot)),
        ItemIdentity::Owned(identity) => match find_identity_slot(sim, *identity)? {
            ItemSlot::Bag(bag, slot) => Some((bag, slot)),
            ItemSlot::Equipment(_) => None,
        },
        ItemIdentity::Hyperlink(_) => None,
    }
}

pub fn partner_level(sim: &SimState, item: &BagItem) -> Option<u16> {
    let identity = item.owned_identity.map(ItemIdentity::Owned);
    identity
        .and_then(|identity| owned_comparison_level(sim, &identity))
        .or_else(|| sim.item_info(item.item_id).map(|info| info.item_level))
}
