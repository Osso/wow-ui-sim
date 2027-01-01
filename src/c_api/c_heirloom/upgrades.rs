use crate::lua_api::globals::combat_verbs::targeting_cursor::cast_waiting;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_housing::c_api::c_heirloom::upgrades::can_upgrade;
use sim_housing::c_api::c_heirloom::upgrades::can_upgrade_from_pending;
use sim_housing::c_api::c_heirloom::upgrades::get_max_upgrade_level;
use sim_housing::c_api::c_heirloom::upgrades::is_pending_upgrade;

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "CanHeirloomUpgradeFromPending",
            can_upgrade_from_pending as rilua::RustFn,
        ),
        ("GetHeirloomMaxUpgradeLevel", get_max_upgrade_level),
        ("IsPendingHeirloomUpgrade", is_pending_upgrade),
        ("UpgradeHeirloom", upgrade_heirloom),
    ] {
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

/// INFERRED: the cast is sent and the heirloom has its new level at once. An heirloom that does not fit keeps
/// the cast waiting.
pub(crate) fn upgrade_from_pending(state: &mut LuaState, heirloom: u32) -> LuaResult<()> {
    if !can_upgrade(&*borrow_state(state)?, heirloom) {
        return Ok(());
    }
    if let Some(row) = borrow_state_mut(state)?
        .world
        .heirlooms
        .iter_mut()
        .find(|row| row.item_id == heirloom)
    {
        row.upgrade_level += 1;
    }
    cast_waiting(state, None)?;
    let reason = create_string(state, "UPGRADE");
    let arguments = [Val::Num(f64::from(heirloom)), reason];
    fire_named_event_state(state, "HEIRLOOMS_UPDATED", &arguments);
    Ok(())
}

fn upgrade_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let heirloom = u32::from_stack(state, 1)?;
    upgrade_from_pending(state, heirloom)?;
    Ok(0)
}
