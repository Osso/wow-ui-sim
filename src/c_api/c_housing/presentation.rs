//! Supplied housing presentation observations. Native acquisition is not simulated.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Both profiles: HousingNeighborhoodUIDocumentation.lua:165.
    let neighborhood = ensure_namespace(state, "C_HousingNeighborhood")?;
    table_set_rust_fn_static(state, neighborhood, "IsNeighborhoodManager", is_manager)?;
    register_exterior_visibility(state)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    super::catalog::register_base_entry_admin(builder)?
        .set_function("SetHousingNeighborhoodManager", supply_manager)?
        .set_function("SetHousingMarketShopEnabled", supply_market_shop_enabled)?
        .set_function(
            "SetHousingFeaturedBundleIDs",
            crate::c_api::c_housing_bundles::supply_featured_bundle_ids,
        )
}

fn is_manager(state: &mut LuaState) -> LuaResult<u32> {
    let manager = borrow_state(state)?.housing.neighborhood_manager;
    state.push(Val::Bool(manager));
    Ok(1)
}

fn supply_manager(state: &mut LuaState) -> LuaResult<u32> {
    let manager = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.housing.neighborhood_manager = manager;
    Ok(0)
}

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
