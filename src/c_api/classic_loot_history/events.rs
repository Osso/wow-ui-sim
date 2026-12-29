//! The events of a group roll in their native order.

use super::model::{HistoryPlayer, HistoryRow, MAX_ACTIVE_ROLLS};
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Add the row of a roll that `world.loot_rolls` has already, and send the events of its start.
pub(crate) fn publish_start(state: &mut LuaState, roll_id: i32) -> LuaResult<()> {
    let (waits, shows) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(row) = new_row(&sim, roll_id) else {
            return Ok(());
        };
        let binds = sim.world.loot_rolls[&roll_id].bind_on_pickup;
        let shows = binds || row.is_currency;
        sim.classic_loot_history.add(row);
        sim.classic_loot_history.waiting.retain(|id| *id != roll_id);
        let waits = active_rolls(&sim) > MAX_ACTIVE_ROLLS;
        if waits {
            sim.classic_loot_history.waiting.push_back(roll_id);
        }
        (waits, shows)
    };
    dispatch_event_now(state, "LOOT_HISTORY_FULL_UPDATE", &[])?;
    expire(state)?;
    if !waits {
        publish_roll(state, roll_id)?;
        publish_item(state, roll_id)?;
    }
    if shows {
        let payload = [Val::Num(f64::from(roll_id)), Val::Bool(false)];
        dispatch_event_now(state, "LOOT_HISTORY_AUTO_SHOW", &payload)?;
    }
    Ok(())
}

/// Rolls that are on the screen or could be: not ended and not in the wait list.
fn active_rolls(sim: &SimState) -> usize {
    let now = sim.clock_now();
    let waiting = &sim.classic_loot_history.waiting;
    let rolls = sim.world.loot_rolls.values();
    rolls
        .filter(|roll| roll.remaining_ms(now) > 0.0 && !waiting.contains(&roll.roll_id))
        .count()
}

fn new_row(sim: &SimState, roll_id: i32) -> Option<HistoryRow> {
    let roll = sim.world.loot_rolls.get(&roll_id)?;
    Some(HistoryRow {
        roll_id,
        item_link: Some(roll.item_link.clone()).filter(|link| !link.is_empty()),
        started_at: roll.started_at,
        is_done: false,
        is_currency: roll.item_link.contains("|Hcurrency:"),
        players: players(sim),
    })
}

/// INFERRED start order: the player, then the party.
fn players(sim: &SimState) -> Vec<HistoryPlayer> {
    let player = |name: Option<String>, class_index: i32, is_me: bool| HistoryPlayer {
        name,
        class_file: class_info_by_index(class_index).1,
        roll_type: None,
        roll: 0,
        is_winner: false,
        is_me,
    };
    let me = player(Some(sim.player.name.clone()), sim.player.class_index, true);
    let party = sim.party_members.iter().map(|member| {
        let name = member.name_cached.then(|| member.name.clone());
        player(name, member.class_index, false)
    });
    std::iter::once(me).chain(party).collect()
}

fn publish_roll(state: &mut LuaState, roll_id: i32) -> LuaResult<()> {
    let Some(roll_time) = roll_time(&*borrow_state(state)?, roll_id) else {
        return Ok(());
    };
    let payload = [Val::Num(f64::from(roll_id)), Val::Num(roll_time), Val::Nil];
    dispatch_event_now(state, "START_LOOT_ROLL", &payload)
}

fn roll_time(sim: &SimState, roll_id: i32) -> Option<f64> {
    Some(sim.world.loot_rolls.get(&roll_id)?.roll_time)
}

fn publish_item(state: &mut LuaState, roll_id: i32) -> LuaResult<()> {
    let link = {
        let sim = borrow_state(state)?;
        let history = &sim.classic_loot_history;
        let row = history.position(roll_id).map(|index| &history.rows[index]);
        row.and_then(|row| row.item_link.clone())
    };
    let Some(link) = link else {
        return Ok(());
    };
    let link = create_string(state, &link);
    // The simulator has no loot handle; the roll ID stands for it, as in LOOT_ROLLS_COMPLETE.
    let payload = [link, Val::Num(f64::from(roll_id))];
    dispatch_event_now(state, "LOOT_ITEM_AVAILABLE", &payload)
}

/// Show waiting rolls after the end of an active roll (INFERRED time).
pub(crate) fn release_waiting(state: &mut LuaState) -> LuaResult<()> {
    loop {
        let next = next_waiting(&mut *borrow_state_mut(state)?);
        let Some(roll_id) = next else {
            return Ok(());
        };
        publish_roll(state, roll_id)?;
    }
}

fn next_waiting(sim: &mut SimState) -> Option<i32> {
    if sim.classic_loot_history.waiting.is_empty() || active_rolls(sim) >= MAX_ACTIVE_ROLLS {
        return None;
    }
    sim.classic_loot_history.waiting.pop_front()
}

pub(super) fn expire(state: &mut LuaState) -> LuaResult<()> {
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        sim.classic_loot_history.expire(now)
    };
    if removed {
        dispatch_event_now(state, "LOOT_HISTORY_FULL_UPDATE", &[])?;
    }
    Ok(())
}

/// The player chose. INFERRED: the server reports the choice at once.
pub(crate) fn publish_choice(state: &mut LuaState, roll_id: i32, roll_type: i32) -> LuaResult<()> {
    let mine = {
        let sim = borrow_state(state)?;
        let history = &sim.classic_loot_history;
        history.position(roll_id).and_then(|row| {
            let players = &history.rows[row].players;
            players.iter().position(|player| player.is_me)
        })
    };
    if let Some(player) = mine {
        record(state, roll_id, player, (Some(roll_type), None))?;
    }
    release_waiting(state)
}

/// Store what the server reports for a player of an open roll, and send its event.
fn record(
    state: &mut LuaState,
    roll_id: i32,
    player: usize,
    (roll_type, roll): (Option<i32>, Option<i32>),
) -> LuaResult<()> {
    let item = {
        let mut sim = borrow_state_mut(state)?;
        let history = &mut sim.classic_loot_history;
        let Some(item) = history.position(roll_id) else {
            return Ok(());
        };
        let Some(entry) = history.rows[item].players.get_mut(player) else {
            return Ok(());
        };
        entry.roll_type = roll_type.or(entry.roll_type);
        entry.roll = roll.unwrap_or(entry.roll);
        item
    };
    let payload = [Val::Num((item + 1) as f64), Val::Num((player + 1) as f64)];
    dispatch_event_now(state, "LOOT_HISTORY_ROLL_CHANGED", &payload)
}

/// End a roll with the results that the host supplies:
/// `{ winner = 2, players = { [2] = { rollType = 1, roll = 87 } } }`. The player indexes are
/// those of the open roll.
pub(crate) fn publish_completion(
    state: &mut LuaState,
    roll_id: i32,
    results: Val,
) -> LuaResult<()> {
    if matches!(results, Val::Table(_)) {
        record_results(state, roll_id, results)?;
    }
    let winner = result_number(state, results, "winner").and_then(|index| {
        let index = usize::try_from(index).ok()?;
        index.checked_sub(1)
    });
    if complete(&mut *borrow_state_mut(state)?, roll_id, winner) {
        dispatch_event_now(state, "LOOT_HISTORY_ROLL_COMPLETE", &[])?;
    }
    Ok(())
}

/// A row with a winner stays as it is.
fn complete(sim: &mut SimState, roll_id: i32, winner: Option<usize>) -> bool {
    let history = &mut sim.classic_loot_history;
    history.waiting.retain(|waiting| *waiting != roll_id);
    let Some(index) = history.position(roll_id) else {
        return false;
    };
    let row = &mut history.rows[index];
    if row.winner_position().is_some() {
        return false;
    }
    row.complete(winner);
    true
}

fn record_results(state: &mut LuaState, roll_id: i32, results: Val) -> LuaResult<()> {
    let count = {
        let sim = borrow_state(state)?;
        let history = &sim.classic_loot_history;
        let row = history.position(roll_id).map(|index| &history.rows[index]);
        row.filter(|row| !row.is_done)
            .map_or(0, |row| row.players.len())
    };
    let players = table_get(state, results, "players");
    for player in 0..count {
        let entry = player_result(state, players, player);
        if !matches!(entry, Val::Table(_)) {
            continue;
        }
        let roll_type = result_number(state, entry, "rollType");
        let roll = result_number(state, entry, "roll");
        record(state, roll_id, player, (roll_type, roll))?;
    }
    Ok(())
}

fn player_result(state: &LuaState, players: Val, player: usize) -> Val {
    let Val::Table(reference) = players else {
        return Val::Nil;
    };
    let table = state.gc.tables.get(reference);
    table.map_or(Val::Nil, |table| table.get_int(player as i64 + 1))
}

fn result_number(state: &mut LuaState, results: Val, key: &str) -> Option<i32> {
    match table_get(state, results, key) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}
