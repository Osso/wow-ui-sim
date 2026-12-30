//! The refund of a bought item. The popup of the merchant names its slot (R88h245 for Forever;
//! the stock dialogs of every client). INFERRED: the server gives the whole price back at once.
use super::super::container_purchase_args::read_optional_equipped;
use super::live_purchase;
use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{forget_stack, is_locked_at};
use crate::lua_api::SimState;
use crate::lua_api::globals::inventory_verbs::clear_cursor_payload;
use crate::lua_api::globals::real::merchant_purchases::{
    Destination, Refusal, changed_slots, fire_purchase, store_purchase,
};
use crate::lua_api::globals::state_backed_queries::dispatch_inventory_full;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const USAGE: &str = "Usage: ContainerRefundItemPurchase(containerIndex, slotIndex [, isEquipped])";

pub(crate) fn confirm(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_optional_equipped(state, 3, USAGE)?;
    let is_held = {
        let sim = borrow_state(state)?;
        if !sim.merchant_frame_open || live_purchase(&sim, slot).is_none() {
            return Ok(0);
        }
        cursor_hold::held_slot(&sim) == Some(slot)
    };
    // The player drops the item on the merchant window, which opens the popup.
    if is_held {
        clear_cursor_payload(state)?;
    }
    let settled = settle(&mut *borrow_state_mut(state)?, slot);
    match settled {
        Ok((slots, currency)) => fire_purchase(state, changed_slots(&slots), currency)?,
        Err(Refusal::NoRoom) => dispatch_inventory_full(state)?,
        Err(Refusal::NoSale) => {}
    }
    Ok(0)
}

/// Takes the item and gives its price back; returns the changed slots and whether a currency
/// came back. Without room for the paid items, nothing changes.
fn settle(sim: &mut SimState, slot: ItemSlot) -> Result<(Vec<ItemSlot>, bool), Refusal> {
    let (identity, record, _) = live_purchase(sim, slot).ok_or(Refusal::NoSale)?;
    let record = record.clone();
    let balance = i64::try_from(record.money)
        .ok()
        .and_then(|money| sim.player.money.checked_add(money))
        .filter(|_| !is_locked_at(sim, slot))
        .ok_or(Refusal::NoSale)?;
    let mut slots = exchange_for_items(sim, slot, &record.items).ok_or(Refusal::NoRoom)?;
    slots.push(slot);
    for &(currency_id, amount) in &record.currencies {
        if let Some(currency) = sim.currency_info.get_mut(&(currency_id as i32)) {
            // The stock dialogs say that the points above the limit are lost.
            let limit = match currency.max_quantity {
                0 => i32::MAX,
                limit => limit,
            };
            currency.quantity = currency.quantity.saturating_add(amount as i32).min(limit);
        }
    }
    sim.player.money = balance;
    forget_stack(sim, Some(identity));
    Ok((slots, !record.currencies.is_empty()))
}

/// Puts `items` into the bags in place of the item of `slot`. An item in a bag leaves its slot
/// free for them.
fn exchange_for_items(
    sim: &mut SimState,
    slot: ItemSlot,
    items: &[(u32, u32)],
) -> Option<Vec<ItemSlot>> {
    let before = (sim.bag_items.clone(), sim.new_bag_items.clone());
    if let ItemSlot::Bag(bag, index) = slot {
        sim.inventory_mut().remove_bag_item((bag, index))?;
    }
    let mut stored = Vec::new();
    for &(item_id, count) in items {
        let Some(slots) = store_purchase(sim, Destination::AnyBag, item_id, count as i32) else {
            (sim.bag_items, sim.new_bag_items) = before;
            return None;
        };
        stored.extend(slots);
    }
    if matches!(slot, ItemSlot::Equipment(_)) {
        cursor_hold::take_from_slot(sim, slot, 1)?;
    }
    Some(stored)
}
