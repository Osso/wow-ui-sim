//! The upgrade of an heirloom: an upgrade item casts a spell that waits for the ID of an heirloom. See
//! `docs/specs/heirloom-upgrades.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const TABLE: &str = include_str!("../../../../../data/heirloom_upgrades.tsv");

/// The item for each upgrade level of the heirloom, from level 0 on.
fn upgrade_items(heirloom: u32) -> impl Iterator<Item = u32> {
    let rows = TABLE.lines().filter_map(|line| line.split_once('\t'));
    let items = rows
        .filter(move |(id, _)| id.parse() == Ok(heirloom))
        .flat_map(|(_, items)| items.split(' '));
    items.filter_map(|item| item.parse().ok())
}

/// The heirloom of the player takes the waiting upgrade item if that is the item of its next level.
pub fn can_upgrade(sim: &SimState, heirloom: u32) -> bool {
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

pub fn is_pending_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let is_pending =
        waiting_spell(state)?.is_some_and(crate::lua_api::game_data::spell_takes_item_id);
    state.push(Val::Bool(is_pending));
    Ok(1)
}

pub fn can_upgrade_from_pending(state: &mut LuaState) -> LuaResult<u32> {
    let heirloom = u32::from_stack(state, 1)?;
    let can = can_upgrade(&*borrow_state(state)?, heirloom);
    state.push(Val::Bool(can));
    Ok(1)
}

pub fn get_max_upgrade_level(state: &mut LuaState) -> LuaResult<u32> {
    let heirloom = u32::from_stack(state, 1)?;
    state.push(Val::Num(upgrade_items(heirloom).count() as f64));
    Ok(1)
}
