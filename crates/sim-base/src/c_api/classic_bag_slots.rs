use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::state::SimState;
use crate::lua_api::state::classic_bag_layout::BANK_CONTAINER;
use crate::lua_api::state::classic_bag_layout::KEYRING_CONTAINER;
use crate::lua_api::state::classic_bag_layout::layout;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::bag_capacities::BAG_CAPACITIES;
use sim_inventory::BagItem;

const KEY_ITEM_CLASS: u8 = 13;

/// Slot count and family of a bag item.
fn bag_capacity(item_id: u32) -> Option<(i32, i32)> {
    let index = BAG_CAPACITIES
        .binary_search_by_key(&item_id, |bag| bag.0)
        .ok()?;
    let (_, slots, family) = BAG_CAPACITIES[index];
    Some((slots, family))
}

pub fn bag_slot_count(item_id: u32) -> Option<i32> {
    bag_capacity(item_id).map(|(slots, _)| slots)
}

pub fn is_bag(item_id: u32) -> bool {
    bag_capacity(item_id).is_some()
}

/// The keyring takes keys only; items without a catalog row pass.
pub fn accepts_item(sim: &SimState, bag: i32, item_id: u32) -> bool {
    layout().is_none()
        || bag != KEYRING_CONTAINER
        || sim
            .item_info(item_id)
            .and_then(|item| item.item_class)
            .is_none_or(|class| class == KEY_ITEM_CLASS)
}

/// The inventory slot shows an item of the bank or the keyring.
pub fn is_mirrored_slot(inventory_slot: i32) -> bool {
    layout().is_some_and(|layout| layout.mirrored_location(inventory_slot).is_some())
}

/// The bank item or key that an inventory slot shows.
pub fn mirrored_item(sim: &SimState, inventory_slot: i32) -> Option<&BagItem> {
    let location = layout()?.mirrored_location(inventory_slot)?;
    sim.bag_items.get(&location)
}

/// The container of a carried or bank bag inventory slot.
pub fn bag_of_slot(sim: &SimState, inventory_slot: i32) -> Option<i32> {
    sim.bag_info
        .iter()
        .find(|(_, info)| info.inventory_slot == Some(inventory_slot))
        .map(|(&bag, _)| bag)
}

/// The container counts its contents on its own slot: quiver, ammo pouch and soul bag
/// (`ItemSubClass.DisplayFlags`, bit 4).
fn counts_its_contents(sim: &SimState, item_id: u32) -> bool {
    let kind = sim.item_kind(item_id);
    kind.is_some_and(|kind| matches!((kind.class, kind.subclass), (1, 1) | (11, _)))
}

/// The count on a bag slot: the stacks of a bag that counts its contents, else 0.
pub fn bag_count(sim: &SimState, bag: i32, item_id: u32) -> i32 {
    if !counts_its_contents(sim, item_id) {
        return 0;
    }
    let contents = sim.bag_items.iter().filter(|((place, _), _)| *place == bag);
    contents.map(|(_, item)| item.stack_count).sum()
}

/// The bag item that sits in the bag slot of a container. An equipped item of
/// that slot wins, as in `GetInventoryItemID`.
pub fn slot_bag_item(sim: &SimState, bag: i32) -> Option<BagItem> {
    let info = sim.bag_info.get(&bag)?;
    let equipped = info
        .inventory_slot
        .and_then(|slot| sim.player.equipped_items.get(&slot));
    let item_id = equipped.map(|item| item.item_id).or(info.item_id)?;
    let recorded = (info.item_id == Some(item_id)).then_some(info);
    Some(BagItem {
        item_id,
        stack_count: 1,
        hyperlink: recorded.and_then(|info| info.hyperlink.clone()),
        durability: None,
        applied_transmog: None,
        owned_identity: equipped
            .and_then(|item| item.owned_identity)
            .or_else(|| recorded?.owned_identity),
    })
}

pub fn is_empty_bag(sim: &SimState, bag: i32) -> bool {
    !sim.bag_items.keys().any(|&(container, _)| container == bag)
}

/// Take the bag out of its slot; a bag with contents stays. Every way of a bag out of
/// its slot goes through here, so that the slot has no item and no size afterwards.
pub fn take_bag(sim: &mut SimState, bag: i32) -> Option<BagItem> {
    if !is_empty_bag(sim, bag) {
        return None;
    }
    let item = slot_bag_item(sim, bag)?;
    let info = sim.bag_info.get_mut(&bag)?;
    (info.item_id, info.num_slots, info.family) = (None, 0, 0);
    (info.name, info.hyperlink, info.owned_identity) = (None, None, None);
    if let Some(slot) = info.inventory_slot {
        sim.player.equipped_items.remove(&slot);
    }
    Some(item)
}

pub fn equip_bag(sim: &mut SimState, bag: i32, item: BagItem) {
    let name = sim.item_info(item.item_id).map(|row| row.name.to_owned());
    let equipped = crate::c_api::item_spell::equipped_from_bag_item(&item);
    if let Some(info) = sim.bag_info.get_mut(&bag) {
        (info.num_slots, info.family) = bag_capacity(item.item_id).unwrap_or_default();
        info.item_id = Some(item.item_id);
        info.name = name;
        info.hyperlink = item.hyperlink;
        info.owned_identity = item.owned_identity;
        if let Some(slot) = info.inventory_slot {
            sim.player.equipped_items.insert(slot, equipped);
        }
    }
}

/// Announce a change of one container slot.
pub fn publish_slot_change(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<()> {
    if bag == BANK_CONTAINER && layout().is_some() {
        let args = [Val::Num(f64::from(slot))];
        return dispatch_event_now(state, "PLAYERBANKSLOTS_CHANGED", &args);
    }
    crate::c_api::new_items::publish_bag_receipt(state, bag)
}

/// What a change of a bag slot did: a bag left it, a bag entered it, or both.
#[derive(Clone, Copy)]
struct BagChange {
    removed: bool,
    added: bool,
}

/// Announce a new bag, or none, in the bag slot of a container. The bag events
/// follow the Mists order; the slot event's place before them is INFERRED.
fn publish_bag_change(state: &mut LuaState, bag: i32, change: BagChange) -> LuaResult<()> {
    let bank_slot = layout().and_then(|layout| {
        let index = layout.bank_bag_index(bag)?;
        Some(layout.first_bag_slot_index + index)
    });
    match bank_slot {
        Some(slot) => publish_slot_change(state, BANK_CONTAINER, slot)?,
        None => {
            let unit = create_string(state, "player");
            dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])?;
        }
    }
    publish_bag_refresh(state, bag, change)
}

fn publish_bag_refresh(state: &mut LuaState, bag: i32, change: BagChange) -> LuaResult<()> {
    let container = [Val::Num(f64::from(bag))];
    if change.removed {
        dispatch_event_now(state, "BAG_CLOSED", &container)?;
    }
    if change.added {
        crate::c_api::new_items::publish_bag_updates(state, [bag])?;
    }
    // The 12340 client has no `BAG_CONTAINER_UPDATE`.
    if ACTIVE != ClientProfile::Wrath {
        dispatch_event_now(state, "BAG_CONTAINER_UPDATE", &[])?;
    }
    crate::c_api::owned_stock::publish_bag_update_delayed(state)
}

pub(crate) fn is_empty_bag_slot(sim: &SimState, bag: i32) -> bool {
    slot_bag_item(sim, bag).is_none()
}

/// Announce the bag slot of a container after a change. The slot had a bag, or not.
pub(crate) fn publish_bag_slot(state: &mut LuaState, bag: i32, had_bag: bool) -> LuaResult<()> {
    let added = !is_empty_bag_slot(&*borrow_state(state)?, bag);
    let change = BagChange {
        removed: had_bag,
        added,
    };
    publish_bag_change(state, bag, change)
}
