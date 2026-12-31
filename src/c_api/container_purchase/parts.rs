//! INFERRED projection: the Lua consumer indexes the paid items and currencies separately.
use super::{container_purchase_args, live_purchase};
use crate::lua_api::globals::real::merchant_purchases::{Cost, describe_cost};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

const ITEM: &str = "GetContainerItemPurchaseItem";
const CURRENCY: &str = "GetContainerItemPurchaseCurrency";

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, ITEM, purchase_item)?;
    table_set_rust_fn_static(state, table, CURRENCY, purchase_currency)
}

fn purchase_item(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, ordinal) = container_purchase_args::read_component(state, ITEM)?;
    let paid = live_purchase(&*borrow_state(state)?, slot)
        .and_then(|(_, record, _)| record.items.get(ordinal).copied());
    let Some((item_id, count)) = paid else {
        return Ok(0);
    };
    publish_cost(state, Cost::Item(item_id, count), "itemCount", "hyperlink")
}

fn purchase_currency(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, ordinal) = container_purchase_args::read_component(state, CURRENCY)?;
    let paid = live_purchase(&*borrow_state(state)?, slot)
        .and_then(|(_, record, _)| record.currencies.get(ordinal).copied());
    let Some((currency_id, amount)) = paid else {
        return Ok(0);
    };
    let cost = Cost::Currency(currency_id, amount);
    publish_cost(state, cost, "currencyCount", "name")
}

fn publish_cost(
    state: &mut LuaState,
    cost: Cost,
    count_key: &'static str,
    text_key: &'static str,
) -> LuaResult<u32> {
    let shown = describe_cost(state, cost)?;
    let text = match cost {
        Cost::Item(..) => shown.link,
        Cost::Currency(..) => shown.currency_name,
    };
    let table = create_table(state);
    let text = text.map_or(Val::Nil, |text| create_string(state, &text));
    table_set_static(state, table, "iconFileID", Val::Num(f64::from(shown.icon)));
    table_set_static(state, table, count_key, Val::Num(f64::from(shown.count)));
    table_set_static(state, table, text_key, text);
    state.push(table);
    Ok(1)
}
