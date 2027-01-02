//! R88h308: the saved-instance tuple is separate from the chat link.
use super::{create_string, saved_row, stack_i32};
use crate::lua_api::state::SavedInstanceRow;
use rilua::{LuaResult, Val, vm::state::LuaState};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const EXTENSION_BLOCKED: u32 = 0x10;

pub(super) fn get_num_saved_world_bosses(state: &mut LuaState) -> LuaResult<u32> {
    let count = super::borrow_state(state)?.world.saved_world_bosses.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn get_saved_world_boss_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1)
        .ok_or_else(|| plain_usage_error(state, "Usage: GetSavedWorldBossInfo(index)"))?;
    let boss = super::borrow_state(state)?
        .world
        .saved_world_bosses
        .get(index.saturating_sub(1) as usize)
        .cloned();
    let values = match boss {
        Some(row) => [
            create_string(state, &row.name),
            Val::Num(f64::from(row.boss_id)),
            Val::Num(f64::from(row.reset_offset)),
        ],
        None => [Val::Nil, Val::Num(0.0), Val::Nil],
    };
    for value in values {
        state.push(value);
    }
    Ok(3)
}

pub(super) fn set_saved_instance_extend(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Val::Bool(extend)) = (stack_i32(state, 1), super::stack_val(state, 2)) else {
        return Err(plain_usage_error(
            state,
            "Usage: SetSavedInstanceExtend(index, extend)",
        ));
    };
    let mut sim = super::borrow_state_mut(state)?;
    if let Some(row) = sim
        .world
        .saved_instances
        .get_mut(index.saturating_sub(1) as usize)
        && row.difficulty_flags & EXTENSION_BLOCKED == 0
    {
        row.extended = extend;
    }
    Ok(0)
}

pub(super) fn get_saved_instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1)
        .ok_or_else(|| plain_usage_error(state, "Usage: GetSavedInstanceInfo(index)"))?;
    let Some(row) = saved_row(state, index) else {
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        state.push(Val::Nil);
        push_details(state, &SavedInstanceRow::default(), "", false);
        return Ok(14);
    };
    let name = create_string(state, &row.name);
    state.push(name);
    state.push(Val::Num(f64::from(row.instance_id as u32)));
    state.push(Val::Num(f64::from(row.reset_offset)));
    let disabled =
        row.difficulty_flags & EXTENSION_BLOCKED != 0 || (!row.extension_policy && !row.extended);
    let label = difficulty_label(state, &row)?;
    push_details(state, &row, &label, disabled);
    Ok(14)
}

#[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
fn difficulty_label(_: &mut LuaState, row: &SavedInstanceRow) -> LuaResult<String> {
    let name = crate::lua_api::globals::real::difficulty_info::saved_difficulty_name;
    Ok(name(row.difficulty).to_owned())
}

/// INFERRED for 3.3.5: the client has no difficulty table with names, and its global strings
/// number the dungeon and the raid difficulties from 1.
#[cfg(feature = "client-wrath")]
fn difficulty_label(state: &mut LuaState, row: &SavedInstanceRow) -> LuaResult<String> {
    let kind = if is_raid(row) { "RAID" } else { "DUNGEON" };
    let key = format!("{kind}_DIFFICULTY{}", row.difficulty);
    let text = crate::c_api::helpers::global_val(state, &key);
    Ok(super::val_to_string(state, text).unwrap_or_default())
}

#[cfg(feature = "client-wowforever")]
fn difficulty_label(state: &mut LuaState, row: &SavedInstanceRow) -> LuaResult<String> {
    Ok(super::borrow_state(state)?
        .forever_difficulty_info
        .get(&(row.difficulty as u32))
        .map(|d| d.name.clone())
        .unwrap_or_default())
}

fn is_raid(row: &SavedInstanceRow) -> bool {
    row.map_type == 2
}

fn push_details(state: &mut LuaState, row: &SavedInstanceRow, label: &str, disabled: bool) {
    let size = match row.difficulty_size {
        0 => u32::from(row.map_size),
        value => value,
    };
    let label = create_string(state, label);
    let completed = row.encounters.iter().filter(|boss| boss.defeated).count();
    for value in [
        Val::Num(f64::from(row.difficulty)),
        Val::Bool(row.locked),
        Val::Bool(row.extended),
        Val::Num(f64::from(row.instance_id2 as u32)),
        Val::Bool(is_raid(row)),
        Val::Num(f64::from(size)),
        label,
        Val::Num(row.encounters.len() as f64),
        Val::Num(completed as f64),
        Val::Bool(disabled),
        Val::Num(f64::from(row.map_id)),
    ] {
        state.push(value);
    }
}
