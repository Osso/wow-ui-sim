//! Host-supplied merchant offer costs, shared by Retail, Forever and Wrath.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, table_get_num};
use crate::lua_api::state::MerchantCostRecord;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const COST_USAGE: &str =
    "Usage: A_Admin.SetMerchantOfferCost(index, price, {{itemID, count}}, {{currencyID, amount}})";

fn read_cost_pairs(state: &mut LuaState, index: i32) -> LuaResult<Vec<(u32, u32)>> {
    let rows = match stack_val(state, index) {
        Val::Nil => return Ok(Vec::new()),
        Val::Table(table) => {
            let rows = state.gc.tables.get(table).map(|t| t.array_slice().to_vec());
            rows.unwrap_or_default()
        }
        _ => return Err(runtime_error(COST_USAGE)),
    };
    if rows.len() > 5 {
        return Err(runtime_error(COST_USAGE));
    }
    rows.into_iter()
        .map(|row| read_cost_pair(state, row))
        .collect()
}

fn read_cost_pair(state: &mut LuaState, row: Val) -> LuaResult<(u32, u32)> {
    let Val::Table(table) = row else {
        return Err(runtime_error(COST_USAGE));
    };
    match (
        table_get_num(state, table, 1.0),
        table_get_num(state, table, 2.0),
    ) {
        (Val::Num(id), Val::Num(n)) if id >= 1.0 && n >= 1.0 => Ok((id as u32, n as u32)),
        _ => Err(runtime_error(COST_USAGE)),
    }
}

fn set_merchant_offer_cost(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let price = f64::from_stack(state, 2)?;
    if !price.is_finite() || price < 0.0 {
        return Err(runtime_error(COST_USAGE));
    }
    let price = price as u64;
    let items = read_cost_pairs(state, 3)?;
    let currencies = read_cost_pairs(state, 4)?;
    let slot = index
        .checked_sub(1)
        .ok_or_else(|| runtime_error(COST_USAGE))?;
    let mut record = MerchantCostRecord {
        price,
        ..MerchantCostRecord::default()
    };
    for (i, (id, n)) in items.into_iter().enumerate() {
        (record.item_costs[i], record.item_cost_counts[i]) = (id, n);
    }
    for (i, (id, n)) in currencies.into_iter().enumerate() {
        (record.currency_costs[i], record.currency_cost_amounts[i]) = (id, n);
    }
    borrow_state_mut(state)?
        .merchant_offer_costs
        .insert(slot, record);
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMerchantOfferCost", set_merchant_offer_cost)
}
