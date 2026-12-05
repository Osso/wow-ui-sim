//! Independent, host-supplied history. Native ordering and cache timing UNKNOWN.
use crate::c_api::currency_list::CurrencyTransferTransaction;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn ready(state: &mut LuaState) -> LuaResult<u32> {
    let ready = borrow_state(state)?
        .currency_list
        .transfer_history
        .is_some();
    state.push(Val::Bool(ready));
    Ok(1)
}

fn row(state: &mut LuaState, transaction: CurrencyTransferTransaction) -> LuaResult<Val> {
    let builder = identity_fields(TableBuilder::new(state), &transaction)?;
    builder
        .set("currencyType", transaction.currency_type)?
        .set(
            "quantityTransferred",
            transaction.quantity_transferred as f64,
        )?
        .set(
            "totalQuantityConsumed",
            transaction.total_quantity_consumed as f64,
        )?
        .set("timestamp", transaction.timestamp as f64)
        .map(TableBuilder::build)
}

fn identity_fields<'a>(
    builder: TableBuilder<'a>,
    transaction: &CurrencyTransferTransaction,
) -> LuaResult<TableBuilder<'a>> {
    builder
        .set(
            "sourceCharacterGUID",
            transaction.source_character_guid.as_str(),
        )?
        .set(
            "sourceCharacterName",
            transaction.source_character_name.as_str(),
        )?
        .set(
            "fullSourceCharacterName",
            transaction.full_source_character_name.as_str(),
        )?
        .set(
            "destinationCharacterGUID",
            transaction.destination_character_guid.as_str(),
        )?
        .set(
            "destinationCharacterName",
            transaction.destination_character_name.as_str(),
        )?
        .set(
            "fullDestinationCharacterName",
            transaction.full_destination_character_name.as_str(),
        )
}

pub(super) fn fetch(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{create_table, table_set_num};
    let records = borrow_state(state)?
        .currency_list
        .transfer_history
        .clone()
        .unwrap_or_default();
    let Val::Table(result) = create_table(state) else {
        return Err(rilua::runtime_error(
            "transfer history table allocation failed",
        ));
    };
    for (index, entry) in records.into_iter().enumerate() {
        let entry = row(state, entry)?;
        table_set_num(state, result, (index + 1) as f64, entry);
    }
    state.push(Val::Table(result));
    Ok(1)
}

pub(crate) fn set_history(state: &mut LuaState) -> LuaResult<u32> {
    let ready = bool::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let records = serde_json::from_str(&json)
        .map_err(|error| rilua::runtime_error(format!("invalid transfer history: {error}")))?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.currency_list.transfer_history = ready.then_some(records);
    }
    fire_named_event_state(state, "CURRENCY_TRANSFER_LOG_UPDATE", &[]);
    Ok(0)
}
