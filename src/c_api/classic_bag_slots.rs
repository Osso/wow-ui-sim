//! Inventory slots that hold a bag (carried bags of all clients, bank bags of the
//! classic ones) or show a container slot (classic bank items and keyring). The
//! contents stay in `SimState::bag_items` and `SimState::bag_info`.

use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state::classic_bag_layout::{
    BANK_BAG_CONTAINER, BANK_CONTAINER, FIRST_BANK_BAG, KEYRING_CONTAINER, layout,
};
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

pub(crate) fn is_bag(item_id: u32) -> bool {
    bag_capacity(item_id).is_some()
}

/// The keyring takes keys only; items without a catalog row pass.
pub(crate) fn accepts_item(sim: &SimState, bag: i32, item_id: u32) -> bool {
    layout().is_none()
        || bag != KEYRING_CONTAINER
        || sim
            .item_info(item_id)
            .and_then(|item| item.item_class)
            .is_none_or(|class| class == KEY_ITEM_CLASS)
}

/// The bank item or key that an inventory slot shows.
pub(crate) fn mirrored_item(sim: &SimState, inventory_slot: i32) -> Option<&BagItem> {
    let location = layout()?.mirrored_location(inventory_slot)?;
    sim.bag_items.get(&location)
}

/// The container of a carried or bank bag inventory slot.
pub(crate) fn bag_of_slot(sim: &SimState, inventory_slot: i32) -> Option<i32> {
    sim.bag_info
        .iter()
        .find(|(_, info)| info.inventory_slot == Some(inventory_slot))
        .map(|(&bag, _)| bag)
}

/// The bag item that sits in the bag slot of a container. An equipped item of
/// that slot wins, as in `GetInventoryItemID`.
pub(crate) fn slot_bag_item(sim: &SimState, bag: i32) -> Option<BagItem> {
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

/// Container -4 reads the bags of the bank bag slots.
pub(crate) fn bank_bag_item(sim: &SimState, container: i32, slot: i32) -> Option<BagItem> {
    let layout = layout()?;
    let in_range = (1..=layout.bank_bag_slots).contains(&slot);
    (container == BANK_BAG_CONTAINER && in_range)
        .then(|| slot_bag_item(sim, FIRST_BANK_BAG + slot - 1))?
}

pub(crate) fn is_empty_bag(sim: &SimState, bag: i32) -> bool {
    !sim.bag_items.keys().any(|&(container, _)| container == bag)
}

/// Take the bag out of its slot; a bag with contents stays. Every way of a bag out of
/// its slot goes through here, so that the slot has no item and no size afterwards.
pub(crate) fn take_bag(sim: &mut SimState, bag: i32) -> Option<BagItem> {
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

pub(crate) fn equip_bag(sim: &mut SimState, bag: i32, item: BagItem) {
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

fn is_unbought(sim: &SimState, bag: i32) -> bool {
    layout()
        .and_then(|layout| layout.bank_bag_index(bag))
        .is_some_and(|index| index > sim.bank_purchased_slots)
}

/// Announce a change of one container slot.
pub(crate) fn publish_slot_change(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<()> {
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

/// `PutItemInBag(invSlot)`: a held bag goes into the slot, another held item into
/// the bag of that slot. A merchant offer is bought into that bag. Returns whether the
/// cursor held an item or an offer.
pub(crate) fn put_in_bag_slot(state: &mut LuaState, inventory_slot: i32) -> LuaResult<bool> {
    let bag = bag_of_slot(&*borrow_state(state)?, inventory_slot);
    if let Some(bag) = bag
        && checkout_held_offer(state, Destination::Bag(bag))?
    {
        return Ok(true);
    }
    let (held, unbought) = {
        let sim = borrow_state(state)?;
        let unbought = bag.is_some_and(|bag| is_unbought(&sim, bag));
        (cursor_hold::held_item(&sim), unbought)
    };
    let (Some(held), Some(bag)) = (held, bag) else {
        return Ok(false);
    };
    if unbought {
        return Ok(true);
    }
    let slot = ItemSlot::Equipment(inventory_slot);
    let is_own_slot = cursor_hold::held_slot(&*borrow_state(state)?) == Some(slot);
    if is_own_slot || is_bag(held.item_id) {
        cursor_hold::drop_on(state, slot)?;
    } else {
        cursor_hold::drop_in_bag(state, bag)?;
    }
    Ok(true)
}

/// Slots on the other side of the bank from a container, in order of use.
fn containers_across_the_bank(bag: i32) -> Option<Vec<i32>> {
    let layout = layout()?;
    let carried = sim_inventory::CARRIED_BAG_IDS;
    let bank_bags = FIRST_BANK_BAG..FIRST_BANK_BAG + layout.bank_bag_slots;
    if carried.contains(&bag) {
        return Some(std::iter::once(BANK_CONTAINER).chain(bank_bags).collect());
    }
    let in_bank = bag == BANK_CONTAINER || layout.bank_bag_index(bag).is_some();
    in_bank.then(|| carried.collect())
}

fn move_across_the_bank(sim: &mut SimState, source: (i32, i32)) -> Option<(i32, i32)> {
    if !sim.bank_frame_open || !sim.bag_items.contains_key(&source) {
        return None;
    }
    let target = containers_across_the_bank(source.0)?
        .into_iter()
        .flat_map(|bag| (1..=sim.inventory().bag_num_slots(bag)).map(move |slot| (bag, slot)))
        .find(|target| !sim.bag_items.contains_key(target))?;
    let item = sim.inventory_mut().remove_bag_item(source)?;
    sim.inventory_mut().insert_new_bag_item(target, item);
    Some(target)
}

/// Right click at an open bank: the item moves to the other side of the bank.
pub(crate) fn transfer_at_bank(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<bool> {
    let target = move_across_the_bank(&mut *borrow_state_mut(state)?, (bag, slot));
    let Some((target_bag, target_slot)) = target else {
        return Ok(false);
    };
    publish_slot_change(state, bag, slot)?;
    publish_slot_change(state, target_bag, target_slot)?;
    Ok(true)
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

/// Pick a bag up from its slot, or drop the held item there. INFERRED: a bag with contents
/// stays in its slot.
pub(crate) fn pickup_bag_slot(state: &mut LuaState, inventory_slot: i32) -> LuaResult<()> {
    if put_in_bag_slot(state, inventory_slot)? {
        return Ok(());
    }
    let is_empty = {
        let sim = borrow_state(state)?;
        bag_of_slot(&sim, inventory_slot).is_some_and(|bag| is_empty_bag(&sim, bag))
    };
    if is_empty {
        cursor_hold::pick_up(state, ItemSlot::Equipment(inventory_slot), None)?;
    }
    Ok(())
}
