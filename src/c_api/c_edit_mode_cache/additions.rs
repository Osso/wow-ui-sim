use super::{EditModeValue, build_layout_info, enum_field_number};
use crate::c_api::helpers::{read_untainted_signed32_argument, read_untainted_truthy_argument};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // EditModeManagerDocumentation.lua: Retail 79, Forever 88.
    table_set_rust_fn_static(state, namespace, "OnLayoutAdded", on_layout_added)?;
    table_set_rust_fn_static(state, namespace, "OnLayoutDeleted", on_layout_deleted)
}

fn on_layout_added(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "OnLayoutAdded";
    const USAGE: &str =
        "Usage: C_EditMode.OnLayoutAdded(addedLayoutIndex, activateNewLayout, isLayoutImported)";
    let added = read_untainted_signed32_argument(state, 1, NAME, USAGE)?;
    let activate = read_untainted_truthy_argument(state, 2, NAME, USAGE)?;
    read_untainted_truthy_argument(state, 3, NAME, USAGE)?;
    let presets = enum_field_number(state, "EditModePresetLayoutsMeta", "NumValues")
        .ok_or_else(|| rilua::runtime_error("Edit Mode preset count is not registered"))?;
    if !accept_added_layout(state, f64::from(added), presets, activate)? {
        return Ok(0);
    }
    let layout_info = build_layout_info(state)?;
    // INFERRED local notification; no reconcile with native persisted settings.
    dispatch_event_now(
        state,
        "EDIT_MODE_LAYOUTS_UPDATED",
        &[layout_info, Val::Bool(false)],
    )?;
    Ok(0)
}

fn accept_added_layout(
    state: &LuaState,
    added: f64,
    presets: f64,
    activate: bool,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let cache = &mut sim.edit_mode_cache;
    let first = presets + 1.0;
    let end = presets + cache.layouts.len() as f64;
    if !(first..=end).contains(&added) {
        return Ok(false);
    }
    if activate {
        cache.active_layout = EditModeValue::Number(added);
    }
    Ok(true)
}

// INFERRED: deleting the active layout selects the first preset. Deleting an
// earlier layout preserves active identity by shifting its one-based index.
fn on_layout_deleted(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "OnLayoutDeleted";
    const USAGE: &str = "Usage: C_EditMode.OnLayoutDeleted(deletedLayoutIndex)";
    let deleted = read_untainted_signed32_argument(state, 1, NAME, USAGE)?;
    let presets = enum_field_number(state, "EditModePresetLayoutsMeta", "NumValues")
        .ok_or_else(|| rilua::runtime_error("Edit Mode preset count is not registered"))?;
    if !update_deleted_layout(state, f64::from(deleted), presets)? {
        return Ok(0);
    }
    let layout_info = build_layout_info(state)?;
    dispatch_event_now(
        state,
        "EDIT_MODE_LAYOUTS_UPDATED",
        &[layout_info, Val::Bool(false)],
    )?;
    Ok(0)
}

fn update_deleted_layout(state: &LuaState, deleted: f64, presets: f64) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let cache = &mut sim.edit_mode_cache;
    let end = presets + cache.layouts.len() as f64;
    if deleted <= presets || deleted > end + 1.0 {
        return Ok(false);
    }
    let active = cache.initial_active_layout().number().unwrap_or(1.0);
    let next = if active == deleted {
        1.0
    } else if active > deleted {
        active - 1.0
    } else {
        active
    };
    cache.active_layout = EditModeValue::Number(next);
    Ok(true)
}
