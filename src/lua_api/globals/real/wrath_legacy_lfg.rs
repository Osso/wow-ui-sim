//! Wrath projection of existing dungeon state; no changes to other profiles.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_api::state_types::LfdDungeonInfo;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn get_lfg_dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .find(|d| d.dungeon_id == id)
        .cloned();
    let Some(row) = row else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_dungeon_info(state, &row);
    Ok(14)
}

fn push_dungeon_info(state: &mut LuaState, row: &LfdDungeonInfo) {
    let name = create_string(state, &row.name);
    let texture = create_string(state, &row.texture_filename);
    let description = create_string(state, &row.description);
    state.push(name);
    push_dungeon_levels(state, row);
    // `LFG_RETURN_VALUES` of LFGFrame.lua:15-28 names slots 1 to 12;
    // LFDFrame.lua:814 reads 13 and 14.
    state.push(texture);
    state.push(Val::Num(row.difficulty as f64));
    state.push(Val::Num(row.max_players as f64));
    state.push(description);
    state.push(Val::Bool(row.is_holiday));
}

fn push_dungeon_levels(state: &mut LuaState, row: &LfdDungeonInfo) {
    for value in [
        row.type_id,
        row.min_level,
        row.max_level,
        row.rec_level,
        row.min_rec_level,
        row.max_rec_level,
        row.expansion_level,
        row.group_id,
    ] {
        state.push(Val::Num(value as f64));
    }
}
/// 3.3.5 `GetLFDChoiceInfo`: dungeon ID to the `LFG_RETURN_VALUES` array of `LFGFrame.lua`.
fn get_lfd_choice_info(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.lfd_dungeons.clone();
    let choices = create_table(state);
    state.push(choices);
    for row in &rows {
        let info = create_table(state);
        set_index(state, choices, row.dungeon_id, info);
        fill_choice_info(state, info, row);
    }
    Ok(1)
}

fn set_index(state: &mut LuaState, table: Val, index: i32, value: Val) {
    let Val::Table(reference) = table else {
        return;
    };
    if let Some(table) = state.gc.tables.get_mut(reference) {
        let _ = table.raw_set(Val::Num(f64::from(index)), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(reference);
}

fn fill_choice_info(state: &mut LuaState, info: Val, row: &LfdDungeonInfo) {
    let name = create_string(state, &row.name);
    set_index(state, info, 1, name);
    let numbers = [
        row.type_id,
        row.min_level,
        row.max_level,
        row.rec_level,
        row.min_rec_level,
        row.max_rec_level,
        row.expansion_level,
        row.group_id,
    ];
    for (index, value) in (2..).zip(numbers) {
        set_index(state, info, index, Val::Num(value.into()));
    }
    let texture = create_string(state, &row.texture_filename);
    set_index(state, info, 10, texture);
    set_index(state, info, 11, Val::Num(row.difficulty.into()));
    set_index(state, info, 12, Val::Num(row.max_players.into()));
}

/// The Raid Browser lists the rows for more than one party.
fn get_lfr_choice_order(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<i32> = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .filter(|row| row.max_players > 5)
        .map(|row| row.dungeon_id)
        .collect();
    let order = create_table(state);
    state.push(order);
    for (index, id) in (1..).zip(ids) {
        set_index(state, order, index, Val::Num(id.into()));
    }
    Ok(1)
}

fn set_lfg_comment(state: &mut LuaState) -> LuaResult<u32> {
    let comment = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    borrow_state_mut(state)?.lfg_comment = comment;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "GetAvailableRoles",
        crate::lua_api::globals::lfg_list::catalog::get_available_roles,
    )?;
    LuaApiMut::register_function(lua, "GetLFDChoiceInfo", get_lfd_choice_info)?;
    LuaApiMut::register_function(
        lua,
        "GetLFDChoiceLockedState",
        crate::lua_api::globals::battlefield_lfg_probes::get_lfg_lock_list,
    )?;
    LuaApiMut::register_function(lua, "GetLFRChoiceOrder", get_lfr_choice_order)?;
    LuaApiMut::register_function(lua, "SetLFGComment", set_lfg_comment)?;
    LuaApiMut::register_function(
        lua,
        "SetLFGHeaderCollapsed",
        crate::lua_api::globals::battlefield_lfg_probes::set_lfg_header_collapsed,
    )?;
    LuaApiMut::register_function(lua, "GetLFGDungeonInfo", get_lfg_dungeon_info)?;
    Ok(())
}
