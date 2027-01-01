//! The upgrade of an heirloom: an upgrade item casts a spell that waits for the ID of an heirloom. See
//! `docs/specs/heirloom-upgrades.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::targeting_cursor::{cast_waiting, waiting_spell};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const TABLE: &str = include_str!("../../../data/heirloom_upgrades.tsv");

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

/// The item for each upgrade level of the heirloom, from level 0 on.
fn upgrade_items(heirloom: u32) -> impl Iterator<Item = u32> {
    let rows = TABLE.lines().filter_map(|line| line.split_once('\t'));
    let items = rows
        .filter(move |(id, _)| id.parse() == Ok(heirloom))
        .flat_map(|(_, items)| items.split(' '));
    items.filter_map(|item| item.parse().ok())
}

/// The heirloom of the player takes the waiting upgrade item if that is the item of its next level.
fn can_upgrade(sim: &SimState, heirloom: u32) -> bool {
    let waiting = sim.pending_target_spell.request();
    let Some(item) = waiting.and_then(|cast| cast.item.as_ref()) else {
        return false;
    };
    let world = &sim.world;
    let known = world.heirlooms.iter().find(|row| row.item_id == heirloom);
    let level = known
        .filter(|_| world.collected_heirlooms.contains(&heirloom))
        .and_then(|row| usize::try_from(row.upgrade_level).ok());
    level.and_then(|level| upgrade_items(heirloom).nth(level)) == Some(item.item_id)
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

fn is_pending_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let is_pending =
        waiting_spell(state)?.is_some_and(crate::lua_api::game_data::spell_takes_item_id);
    state.push(Val::Bool(is_pending));
    Ok(1)
}

fn can_upgrade_from_pending(state: &mut LuaState) -> LuaResult<u32> {
    let heirloom = u32::from_stack(state, 1)?;
    let can = can_upgrade(&*borrow_state(state)?, heirloom);
    state.push(Val::Bool(can));
    Ok(1)
}

fn get_max_upgrade_level(state: &mut LuaState) -> LuaResult<u32> {
    let heirloom = u32::from_stack(state, 1)?;
    state.push(Val::Num(upgrade_items(heirloom).count() as f64));
    Ok(1)
}
