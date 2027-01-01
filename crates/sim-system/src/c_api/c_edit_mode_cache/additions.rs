use super::{layout_context, publish_layout_change};
use crate::c_api::helpers::{read_untainted_signed32_argument, read_untainted_truthy_argument};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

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
    let imported = read_untainted_truthy_argument(state, 3, NAME, USAGE)?;
    let context = layout_context(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let cache = &mut sim.edit_mode_cache;
        if !cache.accept_added_layout(f64::from(added), activate, context) {
            return Ok(0);
        }
        if imported {
            cache.request_reconcile();
        }
    }
    // VERIFIED (item 56e): one event.
    publish_layout_change(state, context.rule_14)?;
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
    publish_layout_change(state, rule_14)?;
    Ok(0)
}
