use super::{build_layout_info, layout_context};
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
    let context = layout_context(state)?;
    let accepted = borrow_state_mut(state)?
        .edit_mode_cache
        .accept_added_layout(f64::from(added), activate, context);
    if !accepted {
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

fn on_layout_deleted(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "OnLayoutDeleted";
    const USAGE: &str = "Usage: C_EditMode.OnLayoutDeleted(deletedLayoutIndex)";
    let deleted = read_untainted_signed32_argument(state, 1, NAME, USAGE)?;
    let rule_14 = super::game_rule_14_active(state);
    let accepted = borrow_state_mut(state)?
        .edit_mode_cache
        .delete_layout(f64::from(deleted), rule_14);
    if !accepted {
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
