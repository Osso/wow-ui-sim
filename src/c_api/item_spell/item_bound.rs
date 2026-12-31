//! The bound state of owned items. The binding row of the tooltip and `C_Item.IsBound` read it here.
//! See `docs/specs/tooltip-item-detail-rows.md`.

use super::c_item::resolve_equipped_location_item;
use super::item_equip::{ensure_identity, identity_at};
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
use sim_data_profile::item_detail_table::item_details;

/// `Enum.ItemBind`.
pub(crate) mod bind {
    pub const NONE: u8 = 0;
    pub const ON_ACQUIRE: u8 = 1;
    pub const ON_EQUIP: u8 = 2;
    pub const ON_USE: u8 = 3;
    pub const QUEST: u8 = 4;
    /// Only Mists has a rule for it.
    pub const UNUSED_QUEST: u8 = 5;
}

pub(crate) fn is_quest_binding(bonding: u8) -> bool {
    bonding == bind::QUEST || (bonding == bind::UNUSED_QUEST && ACTIVE == ClientProfile::Mists)
}

/// INFERRED: the server binds an item when the player gets it, or when he equips it. An item that
/// left its slot stays bound.
pub(crate) fn is_bound(
    sim: &SimState,
    item_id: u32,
    identity: Option<u64>,
    is_equipped: bool,
) -> bool {
    let bonding = bonding(sim, item_id);
    match bonding {
        bind::ON_ACQUIRE => true,
        bind::ON_EQUIP => is_equipped || sim.item_equip.was_bound(identity),
        _ => is_quest_binding(bonding),
    }
}

pub(crate) fn is_bound_at(sim: &SimState, place: ItemSlot) -> bool {
    let is_equipped = matches!(place, ItemSlot::Equipment(_));
    item_at(sim, place).is_some_and(|id| is_bound(sim, id, identity_at(sim, place), is_equipped))
}

/// Bound to the account now, and to the character when it is equipped.
pub(crate) fn is_bound_to_account_until_equip(sim: &SimState, place: ItemSlot) -> bool {
    let binds_later = |id| {
        bonding(sim, id) == bind::ON_EQUIP
            && item_details(id).binds_to_account()
            && !is_bound_at(sim, place)
    };
    item_at(sim, place).is_some_and(binds_later)
}

/// Call it before an item leaves its equipment slot: a bag slot does not show that it was worn.
pub(crate) fn keep_bound(sim: &mut SimState, slot: i32) {
    let place = ItemSlot::Equipment(slot);
    let binds_when_worn = item_at(sim, place).is_some_and(|id| bonding(sim, id) == bind::ON_EQUIP);
    if !binds_when_worn {
        return;
    }
    if let Some(identity) = ensure_identity(sim, place) {
        sim.item_equip.bind(identity);
    }
}

fn bonding(sim: &SimState, item_id: u32) -> u8 {
    sim.item_info(item_id)
        .map_or(bind::NONE, |item| item.bonding)
}

fn item_at(sim: &SimState, place: ItemSlot) -> Option<u32> {
    match place {
        ItemSlot::Bag(bag, slot) => sim.bag_items.get(&(bag, slot)).map(|item| item.item_id),
        ItemSlot::Equipment(slot) => resolve_equipped_location_item(sim, slot).map(|item| item.0),
    }
}
