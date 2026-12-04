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
    table_set_rust_fn_static(state, neighborhood, "IsNeighborhoodManager", is_manager)?;
    // Both profiles: HousingCatalogUIDocumentation.lua:287.
    let catalog = ensure_namespace(state, "C_HousingCatalog")?;
    table_set_rust_fn_static(state, catalog, "HasFeaturedEntries", has_featured_entries)
}

#[cfg(feature = "client-retail")]
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingNeighborhoodManager", supply_manager)?
        .set_function("SetHousingMarketShopEnabled", supply_market_shop_enabled)?
        .set_function(
            "SetHousingFeaturedEntriesAvailable",
            supply_featured_entries,
        )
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

fn has_featured_entries(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?.housing.featured_entries_available;
    state.push(Val::Bool(available));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn supply_featured_entries(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.housing.featured_entries_available = available;
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn supply_market_shop_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.housing.market_shop_enabled = enabled;
    Ok(0)
}
