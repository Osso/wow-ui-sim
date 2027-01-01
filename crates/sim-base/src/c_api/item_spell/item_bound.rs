//! The bound state of owned items. The binding row of the tooltip and `C_Item.IsBound` read it here.
//! See `docs/specs/tooltip-item-detail-rows.md`.

use super::c_item::resolve_equipped_location_item;
use super::item_equip::ensure_identity;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::state::SimState;

/// `Enum.ItemBind`.
pub mod bind {
    pub const NONE: u8 = 0;
    pub const ON_EQUIP: u8 = 2;
}

/// Call it before an item leaves its equipment slot: a bag slot does not show that it was worn.
pub fn keep_bound(sim: &mut SimState, slot: i32) {
    let place = ItemSlot::Equipment(slot);
    let binds_when_worn = item_at(sim, place).is_some_and(|id| bonding(sim, id) == bind::ON_EQUIP);
    if !binds_when_worn {
        return;
    }
    if let Some(identity) = ensure_identity(sim, place) {
        sim.item_equip.bind(identity);
    }
}

pub fn bonding(sim: &SimState, item_id: u32) -> u8 {
    sim.item_info(item_id)
        .map_or(bind::NONE, |item| item.bonding)
}

pub fn item_at(sim: &SimState, place: ItemSlot) -> Option<u32> {
    match place {
        ItemSlot::Bag(bag, slot) => sim.bag_items.get(&(bag, slot)).map(|item| item.item_id),
        ItemSlot::Equipment(slot) => resolve_equipped_location_item(sim, slot).map(|item| item.0),
    }
}
