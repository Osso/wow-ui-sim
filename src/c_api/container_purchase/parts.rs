//! INFERRED projection: the Lua consumer indexes the positive components densely.
use super::{PurchaseComponent, container_purchase_args, live_purchase};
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
    purchase_component(state, ITEM, "itemCount", "hyperlink")
}

fn purchase_currency(state: &mut LuaState) -> LuaResult<u32> {
    purchase_component(state, CURRENCY, "currencyCount", "name")
}

fn purchase_component(
    state: &mut LuaState,
    api: &str,
    quantity_key: &'static str,
    text_key: &'static str,
) -> LuaResult<u32> {
    let (slot, ordinal) = container_purchase_args::read_component(state, api)?;
    let component = {
        let sim = borrow_state(state)?;
        live_purchase(&sim, slot).and_then(|(identity, record, _)| {
            let details = sim.purchase_inputs.details.get(&identity)?;
            let (amounts, parts) = if api == ITEM {
                (&record.item_quantities, &details.items)
            } else {
                (&record.currency_quantities, &details.currencies)
            };
            nth_component(amounts, parts, ordinal)
        })
    };
    let Some(component) = component else {
        return Ok(0);
    };
    publish_component(state, component, quantity_key, text_key);
    Ok(1)
}

fn publish_component(
    state: &mut LuaState,
    (quantity, part): (i64, PurchaseComponent),
    quantity_key: &'static str,
    text_key: &'static str,
) {
    let table = create_table(state);
    let text = create_string(state, &part.text);
    let icon = part
        .icon_file_id
        .map_or(Val::Nil, |icon| Val::Num(f64::from(icon)));
    table_set_static(state, table, "iconFileID", icon);
    table_set_static(state, table, quantity_key, Val::Num(quantity as f64));
    table_set_static(state, table, text_key, text);
    state.push(table);
}

fn nth_component(
    amounts: &[i64; 5],
    details: &[Option<PurchaseComponent>; 5],
    ordinal: usize,
) -> Option<(i64, PurchaseComponent)> {
    let (&amount, part) = amounts
        .iter()
        .zip(details)
        .filter(|(amount, _)| **amount > 0)
        .nth(ordinal)?;
    Some((amount, part.as_ref()?.clone()))
}
