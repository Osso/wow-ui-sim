//! Supplied limited-currency item balances and lifetime totals.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone)]
pub struct LimitedCurrencyItem {
    name: String,
    icon: u32,
    quantity: u32,
    max_quantity: u32,
    total_earned: u32,
}

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "GetLimitedCurrencyItemInfo", get_info)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLimitedCurrencyItemInfo", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let record = LimitedCurrencyItem {
        name: String::from_stack(state, 2)?,
        icon: u32::from_stack(state, 3)?,
        quantity: u32::from_stack(state, 4)?,
        max_quantity: u32::from_stack(state, 5)?,
        total_earned: u32::from_stack(state, 6)?,
    };
    if record.quantity > record.total_earned || record.total_earned > record.max_quantity {
        return Err(runtime_error(
            "expected quantity <= totalEarned <= maxQuantity",
        ));
    }
    borrow_state_mut(state)?
        .limited_currency_items
        .insert(id, record);
    Ok(0)
}

fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("GetLimitedCurrencyItemInfo: expected itemInfo"))?;
    let record = borrow_state(state)?
        .limited_currency_items
        .get(&id)
        .cloned();
    let Some(record) = record else {
        return Ok(0);
    };
    let name = create_string(state, &record.name);
    state.push(name);
    for value in [
        record.icon,
        record.quantity,
        record.max_quantity,
        record.total_earned,
    ] {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(5)
}
