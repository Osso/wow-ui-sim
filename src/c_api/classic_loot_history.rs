//! `C_LootHistory` of Mists, Era and Anniversary: the rolls of the group, newest first.
//! VERIFIED on Mists (answer 345, part 4); INFERRED on Era and Anniversary.
//! Contract: docs/specs/classic-loot-history.md.

mod events;
mod model;

pub(crate) use events::{publish_choice, publish_completion, publish_start, release_waiting};
pub use model::ClassicLootHistory;

use crate::c_api::ensure_namespace;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use model::{HistoryPlayer, HistoryRow};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&'static str, RustFn); 7] = [
        ("GetNumItems", get_num_items),
        ("GetItem", get_item),
        ("GetPlayerInfo", get_player_info),
        ("CanMasterLoot", can_master_loot),
        ("GiveMasterLoot", give_master_loot),
        ("SetExpiration", set_expiration),
        ("GetExpiration", get_expiration),
    ];
    let namespace = ensure_namespace(state, "C_LootHistory")?;
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn number(state: &LuaState, position: i32, usage: &str) -> LuaResult<f64> {
    coerce_number(state, stack_val(state, position))
        .ok_or_else(|| runtime_error(format!("Usage: C_LootHistory.{usage}")))
}

/// Two numbers of a call, both checked before use.
fn two_numbers(state: &LuaState, usage: &str) -> LuaResult<(f64, f64)> {
    Ok((number(state, 1, usage)?, number(state, 2, usage)?))
}

/// The entry at a Lua index, which starts at 1.
fn at<T>(entries: &[T], index: f64) -> Option<&T> {
    (index >= 1.0)
        .then(|| entries.get(index as usize - 1))
        .flatten()
}

fn row(sim: &SimState, index: f64) -> Option<&HistoryRow> {
    at(&sim.classic_loot_history.rows, index)
}

fn get_num_items(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.classic_loot_history.rows.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = number(state, 1, "GetItem(itemIdx)")?;
    let Some(row) = row(&*borrow_state(state)?, index).cloned() else {
        return Ok(0);
    };
    let link = optional_string(state, row.item_link.as_deref());
    let winner = row.winner_position();
    state.push(Val::Num(f64::from(row.roll_id)));
    state.push(link);
    state.push(Val::Num(row.players.len() as f64));
    state.push(Val::Bool(row.is_done));
    state.push(winner.map_or(Val::Nil, |position| Val::Num(position as f64)));
    // The loot model has no master-loot candidates.
    state.push(Val::Bool(false));
    state.push(Val::Bool(row.is_currency));
    Ok(7)
}

fn get_player_info(state: &mut LuaState) -> LuaResult<u32> {
    let (item, player) = two_numbers(state, "GetPlayerInfo(itemIdx, playerIdx)")?;
    let found = row(&*borrow_state(state)?, item)
        .and_then(|row| Some((at(&row.players, player)?.clone(), row.is_done)));
    let Some((player, is_done)) = found else {
        return Ok(0);
    };
    push_player(state, &player, is_done);
    Ok(6)
}

fn push_player(state: &mut LuaState, player: &HistoryPlayer, is_done: bool) {
    let class = player.name.is_some().then_some(player.class_file);
    let name = optional_string(state, player.name.as_deref());
    state.push(name);
    let class = optional_string(state, class);
    state.push(class);
    // A player who did not act counts as a pass only after the end of the roll.
    let roll_type = player.roll_type.or(is_done.then_some(0));
    state.push(roll_type.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    let roll = Some(player.roll).filter(|roll| is_done && *roll > 0);
    state.push(roll.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    state.push(Val::Bool(player.is_winner));
    state.push(Val::Bool(player.is_me));
}

fn optional_string(state: &mut LuaState, text: Option<&str>) -> Val {
    text.map_or(Val::Nil, |text| create_string(state, text))
}

/// No item has a list of master-loot candidates in the loot model, so no call can succeed.
fn can_master_loot(state: &mut LuaState) -> LuaResult<u32> {
    two_numbers(state, "CanMasterLoot(itemIdx, playerIdx)")?;
    Ok(0)
}

fn give_master_loot(state: &mut LuaState) -> LuaResult<u32> {
    two_numbers(state, "GiveMasterLoot(itemIdx, playerIdx)")?;
    Ok(0)
}

fn set_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let (items, seconds) = two_numbers(state, "SetExpiration(numItemsToSave, secondsToSave)")?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.classic_loot_history.items_to_save = items;
        sim.classic_loot_history.seconds_to_save = seconds;
    }
    events::expire(state)?;
    Ok(0)
}

fn get_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let (items, seconds) = {
        let sim = borrow_state(state)?;
        let history = &sim.classic_loot_history;
        (history.items_to_save, history.seconds_to_save)
    };
    state.push(Val::Num(items));
    state.push(Val::Num(seconds));
    Ok(2)
}
