//! Host inputs for the catalog market and filter controls.
use super::HousingCatalogEntryID;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_housing::catalog::market_inputs::FilterGroup;
pub use sim_base::c_api::c_housing::catalog::market_inputs::FilterTag;

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingCartSizeLimit", supply_cart_limit)?
        .set_function("SetHousingCatalogRefundTime", supply_refund_time)?
        .set_function("SetHousingCatalogFilterGroups", supply_filter_groups)
}

fn supply_cart_limit(state: &mut LuaState) -> LuaResult<u32> {
    let limit = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .catalog
        .market_inputs
        .cart_limit = limit;
    Ok(0)
}

fn supply_refund_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = HousingCatalogEntryID {
        entry_type: i32::from_stack(state, 1)?,
        record_id: i32::from_stack(state, 2)?,
    };
    let timestamp = Option::<i64>::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let times = &mut sim.housing.catalog.market_inputs.refund_times;
    if let Some(timestamp) = timestamp {
        times.insert(id, timestamp);
    } else {
        times.remove(&id);
    }
    Ok(0)
}

fn supply_filter_groups(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let groups = serde_json::from_str(&input)
        .map_err(|err| rilua::runtime_error(format!("SetHousingCatalogFilterGroups: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .catalog
        .market_inputs
        .filter_groups = groups;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_HousingCatalog")?;
    for (name, function) in [
        ("GetCartSizeLimit", query_cart_limit as rilua::RustFn),
        (
            "GetCatalogEntryRefundTimeStampByRecordID",
            query_refund_time,
        ),
        ("GetAllFilterTagGroups", query_filter_groups),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn query_cart_limit(state: &mut LuaState) -> LuaResult<u32> {
    let limit = borrow_state(state)?
        .housing
        .catalog
        .market_inputs
        .cart_limit;
    state.push(Val::Num(f64::from(limit)));
    Ok(1)
}

fn query_refund_time(state: &mut LuaState) -> LuaResult<u32> {
    use super::input::read_public_integer;
    let id = HousingCatalogEntryID {
        entry_type: read_public_integer(Val::from_stack(state, 1)?, "entryType")?,
        record_id: read_public_integer(Val::from_stack(state, 2)?, "recordID")?,
    };
    let timestamp = borrow_state(state)?
        .housing
        .catalog
        .market_inputs
        .refund_times
        .get(&id)
        .copied();
    state.push(timestamp.map_or(Val::Nil, |value| Val::Num(value as f64)));
    Ok(1)
}

pub(super) fn query_filter_groups(state: &mut LuaState) -> LuaResult<u32> {
    let groups = borrow_state(state)?
        .housing
        .catalog
        .market_inputs
        .filter_groups
        .clone();
    super::snapshot::push_filter_groups(state, &groups);
    Ok(1)
}
