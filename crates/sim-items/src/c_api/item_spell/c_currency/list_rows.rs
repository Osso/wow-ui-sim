//! Currency list and backpack rows of `C_CurrencyInfo`. Mists has only the legacy globals.

use super::*;
use crate::lua_api::methods::{create_table, table_set};

const CURRENCY_LIST_INFO_HASH_FIELDS: usize = if cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
)) {
    12
} else {
    9
};

pub(super) fn get_list_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(entry) = read_currency_list_entry(state, index)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(display) = read_currency_list_display_info(state, &entry)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table_with_capacity(state, CURRENCY_LIST_INFO_HASH_FIELDS);
    table_set_static(
        state,
        info,
        "currencyTypesID",
        Val::Num(entry.currency_id as f64),
    );
    write_currency_row_display_fields(state, info, &display);
    write_currency_list_status_fields(state, info, &entry);
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    write_modern_currency_list_fields(state, info, index, &entry, &display)?;
    write_currency_list_limits(state, info, &display);
    state.push(info);
    Ok(1)
}

fn write_currency_list_limits(state: &mut LuaState, info: Val, display: &CurrencyInfo) {
    table_set_static(
        state,
        info,
        "maxQuantity",
        Val::Num(display.max_quantity as f64),
    );
    table_set_static(state, info, "quality", Val::Num(display.quality as f64));
}

fn write_currency_row_display_fields(state: &mut LuaState, table: Val, display: &CurrencyInfo) {
    let name = create_string(state, &display.name);
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "quantity", Val::Num(display.quantity as f64));
    table_set_static(
        state,
        table,
        "iconFileID",
        Val::Num(display.icon_file_id as f64),
    );
}

fn write_currency_list_status_fields(
    state: &mut LuaState,
    info: Val,
    entry: &currency_data::CurrencyEntry,
) {
    table_set_static(state, info, "isHeader", Val::Bool(entry.is_header));
    table_set_static(
        state,
        info,
        "isHeaderExpanded",
        Val::Bool(entry.is_header_expanded),
    );
    table_set_static(
        state,
        info,
        "isShowInBackpack",
        Val::Bool(entry.is_show_in_backpack),
    );
}

pub(super) fn get_backpack_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(entry) = read_backpack_currency_entry(state, index)? else {
        return Ok(0);
    };
    let display = borrow_state(state)?
        .currency_info
        .get(&entry.currency_id)
        .cloned();
    let Some(display) = display else {
        return Ok(0);
    };
    let info = create_table(state);
    table_set(
        state,
        info,
        "currencyTypesID",
        Val::Num(entry.currency_id as f64),
    );
    write_currency_row_display_fields(state, info, &display);
    state.push(info);
    Ok(1)
}
