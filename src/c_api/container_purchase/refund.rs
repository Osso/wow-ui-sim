//! Retail and Forever ContainerDocumentation.lua:36. R88h245 verifies the Forever popup location. Retail local settlement is INFERRED.
use super::{container_purchase_args::PurchaseSlot, live_purchase};
use crate::c_api::classic_bag_slots;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{identity_at, is_locked_at};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn confirm(state: &mut LuaState) -> LuaResult<u32> {
    let selection = super::container_purchase_args::read_refund(state)?;
    let settled = settle(&mut *borrow_state_mut(state)?, selection);
    if let Some(location) = settled {
        publish_settlement(state, location)?;
    }
    Ok(0)
}

fn settle(sim: &mut SimState, selection: PurchaseSlot) -> Option<ItemSlot> {
    if !sim.merchant_frame_open {
        return None;
    }
    let (identity, purchase, _) = live_purchase(sim, selection)?;
    let location = selected_location(selection);
    if identity_at(sim, location) != Some(identity) || is_locked_at(sim, location) {
        return None;
    }
    // Display records do not supply the identities needed to reimburse tokens.
    if purchase.money == 0 || has_non_money_cost(purchase) {
        return None;
    }
    let balance = sim
        .player
        .money
        .checked_add(i64::try_from(purchase.money).ok()?)?;
    remove_refunded_item(sim, location)?;
    sim.player.money = balance;
    sim.purchase_inputs.records.remove(&identity);
    Some(location)
}

fn selected_location((container, slot, equipped): PurchaseSlot) -> ItemSlot {
    if equipped {
        ItemSlot::Equipment(slot + 1)
    } else {
        ItemSlot::Bag(container.wrapping_add(1), slot + 1)
    }
}

fn has_non_money_cost(purchase: &super::PurchaseRecord) -> bool {
    purchase
        .item_quantities
        .iter()
        .chain(&purchase.currency_quantities)
        .any(|&qty| qty > 0)
}

fn remove_refunded_item(sim: &mut SimState, location: ItemSlot) -> Option<()> {
    match location {
        ItemSlot::Bag(bag, slot) => sim.bag_items.remove(&(bag, slot)).map(|_| ()),
        ItemSlot::Equipment(slot) => match classic_bag_slots::bag_of_slot(sim, slot) {
            Some(bag) => classic_bag_slots::take_bag(sim, bag).map(|_| ()),
            None => sim.player.equipped_items.remove(&slot).map(|_| ()),
        },
    }
}

fn publish_settlement(state: &mut LuaState, location: ItemSlot) -> LuaResult<()> {
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    match location {
        ItemSlot::Bag(bag, _) => {
            dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(bag))])?;
            dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
        }
        ItemSlot::Equipment(slot) => dispatch_event_now(
            state,
            "PLAYER_EQUIPMENT_CHANGED",
            &[Val::Num(f64::from(slot)), Val::Bool(false)],
        )?,
    }
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])
}
