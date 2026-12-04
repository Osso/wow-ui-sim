//! Supplied housing presentation observations. Native acquisition is not simulated.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(feature = "client-retail")]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Both profiles: HousingNeighborhoodUIDocumentation.lua:165.
    let neighborhood = ensure_namespace(state, "C_HousingNeighborhood")?;
    table_set_rust_fn_static(state, neighborhood, "IsNeighborhoodManager", is_manager)?;
    // Both profiles: HousingCatalogUIDocumentation.lua:287.
    let catalog = ensure_namespace(state, "C_HousingCatalog")?;
    table_set_rust_fn_static(state, catalog, "HasFeaturedEntries", has_featured_entries)?;
    register_exterior_visibility(state)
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

fn register_exterior_visibility(state: &mut LuaState) -> LuaResult<()> {
    // Both profiles: HouseExteriorUIDocumentation.lua:141, 182.
    let exterior = ensure_namespace(state, "C_HouseExterior")?;
    table_set_rust_fn_static(state, exterior, "IsExteriorDecorHidden", is_exterior_hidden)?;
    table_set_rust_fn_static(
        state,
        exterior,
        "SetExteriorDecorHidden",
        set_exterior_hidden,
    )
}

fn is_exterior_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let hidden = borrow_state(state)?.housing.exterior_decor_hidden;
    state.push(Val::Bool(hidden));
    Ok(1)
}

fn set_exterior_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let hidden = bool::from_stack(state, 1)?;
    let previous = {
        let mut sim = borrow_state_mut(state)?;
        std::mem::replace(&mut sim.housing.exterior_decor_hidden, hidden)
    };
    // INFERRED: signal a real transition after committing the new value.
    if previous != hidden {
        dispatch_event_now(
            state,
            "HOUSE_EXTERIOR_DECOR_HIDDEN_CHANGED",
            &[Val::Bool(hidden)],
        )?;
    }
    Ok(0)
}
