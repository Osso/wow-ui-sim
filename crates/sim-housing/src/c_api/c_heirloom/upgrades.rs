//! The upgrade of an heirloom: an upgrade item casts a spell that waits for the ID of an heirloom. See
//! `docs/specs/heirloom-upgrades.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::heirloom_upgrades::upgrades_of;

/// The link of an heirloom of the collection. INFERRED: an heirloom that the player upgraded has the bonus list
/// of its level.
pub fn heirloom_link(sim: &SimState, heirloom: u32) -> Option<String> {
    let world = &sim.world;
    let row = world.heirlooms.iter().find(|row| row.item_id == heirloom)?;
    let is_collected = world.collected_heirlooms.contains(&heirloom);
    let level = usize::try_from(row.upgrade_level)
        .ok()
        .filter(|_| is_collected);
    let upgrade = level
        .and_then(|level| level.checked_sub(1))
        .and_then(|index| upgrades_of(heirloom).get(index).copied());
    let bonus = upgrade.map_or_else(String::new, |upgrade| format!("1:{}", upgrade.bonus_list));
    let name = &row.name;
    Some(format!(
        "|cff00ccff|Hitem:{heirloom}::::::::80::::{bonus}:|h[{name}]|h|r"
    ))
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
    level
        .and_then(|level| upgrades_of(heirloom).get(level).copied())
        .is_some_and(|upgrade| upgrade.item == item.item_id)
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
    state.push(Val::Num(upgrades_of(heirloom).len() as f64));
    Ok(1)
}
