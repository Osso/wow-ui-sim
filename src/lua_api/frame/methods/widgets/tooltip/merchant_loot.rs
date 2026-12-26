//! Setters of the merchant and loot rows for the clients without Retail tooltip data.
//! Each resolves the row to an item or a currency.

use super::content::{lua_number, replace_then_show};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::merchant_purchases::{Cost, costs, offer};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::{LootSlot, SimState};
use crate::lua_bridge::{stack_val, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val};

const METHODS: &[(&str, RustFn)] = &[
    ("SetBuybackItem", set_buyback_item),
    ("SetLootItem", set_loot_item),
    ("SetLootRollItem", set_loot_roll_item),
    ("SetMerchantCostItem", set_merchant_cost_item),
    ("SetMerchantItem", set_merchant_item),
];

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    // The 3.3.5a loot window has no currency slot.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetLootCurrency", set_loot_currency)?;
    }
    Ok(())
}

/// A slot, index or ID argument. The methods return no value, and an empty or unknown row
/// keeps the old content (Mists 5.5.4, clean room answer 195; INFERRED for the others).
pub(super) fn row_argument(state: &LuaState, position: i32) -> LuaResult<i64> {
    lua_number(state, stack_val(state, position))
        .map(|number| number as i64)
        .ok_or_else(|| rilua::runtime_error("tooltip setter: a number is expected"))
}

/// Shows the item that `find` gives for the 1-based row in the first argument.
pub(super) fn show_row(
    state: &mut LuaState,
    find: fn(&SimState, i64) -> Option<u32>,
) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = row_argument(state, 2)?;
    let item_id = find(&*borrow_state(state)?, row);
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}

pub(super) fn show_item(state: &mut LuaState, tooltip_id: u64, item_id: u32) -> LuaResult<()> {
    let args = [Val::Num(f64::from(item_id))];
    let script = Some("OnTooltipSetItem");
    replace_then_show(state, tooltip_id, "GetItemByID", &args, script)
}

/// Shows a currency as `C_TooltipInfo.GetCurrencyByID` of this client gives it.
pub(super) fn show_currency(
    state: &mut LuaState,
    tooltip_id: u64,
    currency_id: f64,
    quantity: Option<i32>,
) -> LuaResult<()> {
    let quantity = quantity.map_or(Val::Nil, |quantity| Val::Num(f64::from(quantity)));
    let args = [Val::Num(currency_id), quantity];
    replace_then_show(state, tooltip_id, "GetCurrencyByID", &args, None)
}

pub(super) fn position(row: i64) -> Option<usize> {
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

fn set_loot_currency(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = row_argument(state, 2)?;
    let currency = loot_currency(&*borrow_state(state)?, row);
    if let Some((currency_id, quantity)) = currency {
        show_currency(state, tooltip_id, f64::from(currency_id), Some(quantity))?;
    }
    Ok(0)
}

fn loot_currency(sim: &SimState, row: i64) -> Option<(i32, i32)> {
    match sim.loot_slot_at(position(row)?)? {
        LootSlot::Currency {
            currency_id,
            quantity,
        } => Some((*currency_id, *quantity)),
        LootSlot::Item(_) | LootSlot::Coin { .. } => None,
    }
}

fn set_loot_roll_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, roll_id| {
        let roll = sim.world.loot_rolls.get(&i32::try_from(roll_id).ok()?)?;
        roll.descriptor.as_ref().map(|item| item.item_id)
    })
}

/// `SetMerchantCostItem(row, ordinal)`: one part of the extended cost, in the ordinal
/// order of `GetMerchantItemCostItem`. The currency builder runs no `OnTooltipSetItem`.
fn set_merchant_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = row_argument(state, 2)?;
    let ordinal = row_argument(state, 3)?;
    let cost = merchant_cost(&*borrow_state(state)?, row, ordinal);
    match cost {
        Some(Cost::Item(item_id, _)) => {
            show_item(state, tooltip_id, item_id)?;
        }
        Some(Cost::Currency(currency_id, _)) => {
            show_currency(state, tooltip_id, f64::from(currency_id), None)?;
        }
        None => {}
    }
    Ok(0)
}

fn merchant_cost(sim: &SimState, row: i64, ordinal: i64) -> Option<Cost> {
    let (_, _, record) = offer(sim, row)?;
    costs(&record).get(position(ordinal)?).copied()
}
