//! Supplied housing presentation observations. Native acquisition is not simulated.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::borrow_state;
#[cfg(feature = "client-retail")]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(feature = "client-retail")]
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Both profiles: HousingNeighborhoodUIDocumentation.lua:165.
    let neighborhood = ensure_namespace(state, "C_HousingNeighborhood")?;
    table_set_rust_fn_static(state, neighborhood, "IsNeighborhoodManager", is_manager)
}

#[cfg(feature = "client-retail")]
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingNeighborhoodManager", supply_manager)
}

fn is_manager(state: &mut LuaState) -> LuaResult<u32> {
    let manager = borrow_state(state)?.housing.neighborhood_manager;
    state.push(Val::Bool(manager));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn supply_manager(state: &mut LuaState) -> LuaResult<u32> {
    let manager = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.housing.neighborhood_manager = manager;
    Ok(0)
}
