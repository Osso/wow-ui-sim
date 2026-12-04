//! INFERRED: current house-chest capacity and exemption totals are a host snapshot.
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default)]
pub struct StorageCounts {
    pub total: u32,
    pub exempt: u32,
    pub maximum: u32,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingStorageCounts", set_counts)
}

fn set_counts(state: &mut LuaState) -> LuaResult<u32> {
    let counts = StorageCounts {
        total: u32::from_stack(state, 1)?,
        exempt: u32::from_stack(state, 2)?,
        maximum: u32::from_stack(state, 3)?,
    };
    if counts.exempt > counts.total {
        return Err(runtime_error("exempt storage count exceeds total"));
    }
    borrow_state_mut(state)?.housing.catalog.storage_counts = counts;
    Ok(0)
}

pub(in crate::c_api::c_housing) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_HousingCatalog")?;
    table_set_rust_fn_static(state, namespace, "GetDecorTotalOwnedCount", total_owned)?;
    table_set_rust_fn_static(state, namespace, "GetDecorMaxOwnedCount", maximum_owned)
}

fn total_owned(state: &mut LuaState) -> LuaResult<u32> {
    let counts = borrow_state(state)?.housing.catalog.storage_counts.clone();
    state.push(Val::Num(f64::from(counts.total)));
    state.push(Val::Num(f64::from(counts.exempt)));
    Ok(2)
}

fn maximum_owned(state: &mut LuaState) -> LuaResult<u32> {
    let maximum = borrow_state(state)?.housing.catalog.storage_counts.maximum;
    state.push(Val::Num(f64::from(maximum)));
    Ok(1)
}
