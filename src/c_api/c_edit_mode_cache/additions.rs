use super::{EditModeValue, build_layout_info};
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
    let rule_14 = super::game_rule_14_active(state);
    if !accept_added_layout(state, f64::from(added), activate, rule_14)? {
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
    activate: bool,
    rule_14: bool,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let cache = &mut sim.edit_mode_cache;
    let presets = cache.preset_count();
    let first = presets + 1.0;
    let end = presets + cache.visible_layout_count(rule_14) as f64;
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
    let rule_14 = super::game_rule_14_active(state);
    if !update_deleted_layout(state, f64::from(deleted), rule_14)? {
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

fn update_deleted_layout(state: &LuaState, deleted: f64, rule_14: bool) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let cache = &mut sim.edit_mode_cache;
    let presets = cache.preset_count();
    let end = presets + cache.layouts.len() as f64;
    if deleted <= presets || deleted > end + 1.0 {
        return Ok(false);
    }
    cache.preserve_deleted_row_bytes((deleted - presets) as usize, rule_14);
    let active = cache.initial_active_layout().number().unwrap_or(0.0);
    // PRESERVATION (base shim additions): deleting the active custom row
    // selects index 1 (first preset), not the Q7 unset sentinel 0.
    let next = if active == deleted {
        1.0
    } else if active > deleted {
        active - 1.0
    } else {
        active
    };
    cache.active_layout = EditModeValue::Number(next);
    // Vendor DeleteLayout removes the row and shifts higher indices.
    for slot in &mut cache.character_slots {
        if *slot == deleted {
            *slot = 0.0;
        } else if *slot > deleted {
            *slot -= 1.0;
        }
    }
    Ok(true)
}
