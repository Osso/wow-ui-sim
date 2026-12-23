//! Wrath item setters for merchant and loot rows. Each resolves the row to an item.

use super::content::show_item_tooltip;
use crate::lua_api::globals::real::merchant_purchases::{Cost, costs, offer};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::{LootSlot, SimState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub(super) const METHODS: &[(&str, RustFn)] = &[
    ("SetBuybackItem", set_buyback_item),
    ("SetLootItem", set_loot_item),
    ("SetLootRollItem", set_loot_roll_item),
    ("SetMerchantCostItem", set_merchant_cost_item),
    ("SetMerchantItem", set_merchant_item),
];

/// Shows the item that `find` gives for the 1-based row in the first argument.
fn show_row(state: &mut LuaState, find: fn(&SimState, i64) -> Option<u32>) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = i64::from_stack(state, 2)?;
    let item_id = find(&*borrow_state(state)?, row);
    if let Some(item_id) = item_id {
        show_item_tooltip(state, tooltip_id, Val::Num(f64::from(item_id)))?;
    }
    Ok(0)
}

fn position(row: i64) -> Option<usize> {
    usize::try_from(row.checked_sub(1)?).ok()
}

fn set_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        offer(sim, row).map(|(_, item_id, _)| item_id)
    })
}

fn set_buyback_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        let entry = sim.merchant_buyback_items.get(position(row)?)?;
        Some(entry.item_id)
    })
}

fn set_loot_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        match sim.loot_slot_at(position(row)?)? {
            LootSlot::Item(item) => Some(item.item_id),
            LootSlot::Currency { .. } | LootSlot::Coin { .. } => None,
        }
    })
}

fn set_loot_roll_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, roll_id| {
        let roll = sim.world.loot_rolls.get(&i32::try_from(roll_id).ok()?)?;
        roll.descriptor.as_ref().map(|item| item.item_id)
    })
}

/// `SetMerchantCostItem(row, ordinal)`: one item of the extended cost.
fn set_merchant_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = i64::from_stack(state, 2)?;
    let ordinal = i64::from_stack(state, 3)?;
    let item_id = cost_item(&*borrow_state(state)?, row, ordinal);
    if let Some(item_id) = item_id {
        show_item_tooltip(state, tooltip_id, Val::Num(f64::from(item_id)))?;
    }
    Ok(0)
}

fn cost_item(sim: &SimState, row: i64, ordinal: i64) -> Option<u32> {
    let (_, _, record) = offer(sim, row)?;
    costs(&record)
        .into_iter()
        .filter_map(|cost| match cost {
            Cost::Item(item_id, _) => Some(item_id),
            Cost::Currency(..) => None,
        })
        .nth(position(ordinal)?)
}
