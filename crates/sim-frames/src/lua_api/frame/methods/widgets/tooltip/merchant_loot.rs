//! Setters of the merchant and loot rows for the clients without Retail tooltip data.
//! Each resolves the row to an item or a currency.

use super::content::{lua_number, replace_then_show};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::{LootSlot, SimState};
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// A slot, index or ID argument. The methods return no value, and an empty or unknown row
/// keeps the old content (Mists 5.5.4, clean room answer 195; INFERRED for the others).
pub fn row_argument(state: &LuaState, position: i32) -> LuaResult<i64> {
    lua_number(state, stack_val(state, position))
        .map(|number| number as i64)
        .ok_or_else(|| rilua::runtime_error("tooltip setter: a number is expected"))
}

/// Shows the item that `find` gives for the 1-based row in the first argument.
pub fn show_row(state: &mut LuaState, find: fn(&SimState, i64) -> Option<u32>) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let row = row_argument(state, 2)?;
    let item_id = find(&*borrow_state(state)?, row);
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}

pub fn show_item(state: &mut LuaState, tooltip_id: u64, item_id: u32) -> LuaResult<()> {
    let args = [Val::Num(f64::from(item_id))];
    let script = Some("OnTooltipSetItem");
    replace_then_show(state, tooltip_id, "GetItemByID", &args, script)
}

/// Shows a currency as `C_TooltipInfo.GetCurrencyByID` of this client gives it.
pub fn show_currency(
    state: &mut LuaState,
    tooltip_id: u64,
    currency_id: f64,
    quantity: Option<i32>,
) -> LuaResult<()> {
    let quantity = quantity.map_or(Val::Nil, |quantity| Val::Num(f64::from(quantity)));
    let args = [Val::Num(currency_id), quantity];
    replace_then_show(state, tooltip_id, "GetCurrencyByID", &args, None)
}

pub fn position(row: i64) -> Option<usize> {
    usize::try_from(row.checked_sub(1)?).ok()
}

pub fn set_buyback_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        let entry = sim.merchant_buyback_items.get(position(row)?)?;
        Some(entry.item_id)
    })
}

pub fn set_loot_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, row| {
        match sim.loot_slot_at(position(row)?)? {
            LootSlot::Item(item) => Some(item.item_id),
            LootSlot::Currency { .. } | LootSlot::Coin { .. } => None,
        }
    })
}

pub fn set_loot_currency(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn set_loot_roll_item(state: &mut LuaState) -> LuaResult<u32> {
    show_row(state, |sim, roll_id| {
        let roll = sim.world.loot_rolls.get(&i32::try_from(roll_id).ok()?)?;
        roll.descriptor.as_ref().map(|item| item.item_id)
    })
}
