//! Ordinary housing basic-mode state. Placement and collision effects are unmodeled.

mod pending_input;

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use pending_input::read_variant_id;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Replaces three unconditional Lua publishers without gating other basic-mode APIs.
pub(super) fn register_pending(state: &mut LuaState) -> LuaResult<()> {
    let basic_mode = ensure_namespace(state, "C_HousingBasicMode")?;
    let functions: &[(&str, rilua::RustFn)] = &[
        ("StartPlacingNewDecor", start_placing_new_decor),
        ("IsPlacingNewDecor", is_placing_new_decor),
        ("CancelActiveEditing", cancel_active_editing),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, basic_mode, name, function)?;
    }
    Ok(())
}

fn start_placing_new_decor(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_variant_id(state)?;
    let mut sim = borrow_state_mut(state)?;
    // Inferred eligibility only: no reservation, instance, selection or event.
    if sim
        .housing
        .catalog
        .variants
        .get(&id)
        .is_some_and(|record| record.num_stored > 0)
    {
        sim.housing.pending_new_decor = Some(id);
    }
    Ok(0)
}

fn is_placing_new_decor(state: &mut LuaState) -> LuaResult<u32> {
    let pending = {
        let housing = &borrow_state(state)?.housing;
        housing.pending_new_decor.is_some() || housing.pending_preview.is_some()
    };
    state.push(Val::Bool(pending));
    Ok(1)
}

fn cancel_active_editing(state: &mut LuaState) -> LuaResult<u32> {
    // Bounded cancellation inference; placed/customize state stays untouched.
    #[cfg(modern_retail_api)]
    super::preview::cancel_placement(state)?;
    borrow_state_mut(state)?.housing.pending_new_decor = None;
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let basic_mode = ensure_namespace(state, "C_HousingBasicMode")?;
    table_set_rust_fn_static(
        state,
        basic_mode,
        "IsFreePlaceEnabled",
        is_free_place_enabled,
    )?;
    table_set_rust_fn_static(
        state,
        basic_mode,
        "SetFreePlaceEnabled",
        set_free_place_enabled,
    )?;
    register_grid_preferences(state)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn is_free_place_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = !borrow_state(state)?.housing.free_place_disabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn set_free_place_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // Simulator validation policy; native coercion and exact errors are unverified.
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetFreePlaceEnabled requires a boolean",
        ));
    };
    borrow_state_mut(state)?.housing.free_place_disabled = !enabled;
    Ok(0)
}

// INFERRED: Retail/PTR/Forever HousingBasicModeUIDocumentation.lua:70,79,165,175;
// HousingDecorUIDocumentation.lua:272,352 and HousingExpertModeUIDocumentation.lua:82,142.
// HousingFramesUtil.SetGridVisible sets the decor namespace, while the basic-mode
// button reads its own namespace. Both project the same local grid preference.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn register_grid_preferences(state: &mut LuaState) -> LuaResult<()> {
    for namespace in [
        "C_HousingBasicMode",
        "C_HousingDecor",
        "C_HousingExpertMode",
    ] {
        let ns = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, ns, "IsGridVisible", grid_visible)?;
        table_set_rust_fn_static(state, ns, "SetGridVisible", set_grid_visible)?;
    }
    let ns = ensure_namespace(state, "C_HousingBasicMode")?;
    table_set_rust_fn_static(state, ns, "IsGridSnapEnabled", grid_snap_enabled)?;
    table_set_rust_fn_static(state, ns, "SetGridSnapEnabled", set_grid_snap_enabled)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn grid_visible(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.grid_visible;
    state.push(Val::Bool(value));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn set_grid_visible(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let value = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        std::mem::replace(&mut sim.housing.grid_visible, value) != value
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "HOUSING_DECOR_GRID_VISIBILITY_STATUS_CHANGED",
            &[Val::Bool(value)],
        )?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn grid_snap_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.grid_snap_enabled;
    state.push(Val::Bool(value));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn set_grid_snap_enabled(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let value = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        std::mem::replace(&mut sim.housing.grid_snap_enabled, value) != value
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "HOUSING_DECOR_GRID_SNAP_STATUS_CHANGED",
            &[Val::Bool(value)],
        )?;
    }
    Ok(0)
}
