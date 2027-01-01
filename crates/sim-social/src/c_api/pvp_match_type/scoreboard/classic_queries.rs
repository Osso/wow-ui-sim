//! The rows and columns of the score as value lists. VERIFIED: the captures of Mists and Era have
//! these globals, Retail, PTR and Forever only `GetBattlefieldTeamInfo`; the order of the values is that of the
//! stock `WorldStateFrame.lua` (Vanilla:130,175,219,270; TBC:215,276,310; Wrath:600,662,686,731).

use super::{Score, StatColumn};
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetBattlefieldTeamInfo", team_info)?;
    #[cfg(modern_retail_api)]
    {
        table_set_rust_fn_static(state, global, "GetBattlegroundPoints", battleground_points)?;
        // Its `BattlemasterList` row 99 is in none of the three clients: no values.
        let no_values = crate::c_api::helpers::checked::<()>;
        table_set_rust_fn_static(state, global, "GetRatedBattleGroundInfo", no_values)?;
    }
    if cfg!(not(modern_retail_api)) {
        table_set_rust_fn_static(state, global, "GetBattlefieldScore", score)?;
        table_set_rust_fn_static(state, global, "GetBattlefieldStatData", stat_data)?;
        table_set_rust_fn_static(state, global, "GetNumBattlefieldStats", count_stats)?;
        table_set_rust_fn_static(state, global, "GetBattlefieldStatInfo", stat_info)?;
    }
    Ok(())
}

/// Column of the sort keys `stat1`, `stat2`, ...
pub(super) fn sorted_stat_column<'a>(
    key: &str,
    columns: &'a [StatColumn],
) -> Option<&'a StatColumn> {
    let index: usize = key.strip_prefix("stat")?.parse().ok()?;
    columns.get(index.checked_sub(1)?)
}

/// The one-based index at a stack position, as an index of a slice.
fn row_index(state: &LuaState, position: i32) -> LuaResult<usize> {
    let index = i32::from_stack(state, position)?;
    Ok(usize::try_from(index).unwrap_or(0).wrapping_sub(1))
}

/// `GetBattlefieldTeamInfo(team)`: name, rating, new rating, matchmaking rating, players.
/// Without an arena team the name is nil: the stock window tests it. INFERRED: -1 for a rating
/// that failed is a value that the host supplies.
fn team_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_integer(state, "Usage: GetBattlefieldTeamInfo(index)")?;
    let found = {
        let sim = borrow_state(state)?;
        usize::try_from(index)
            .ok()
            .and_then(|index| sim.scoreboard.teams.get(index))
            .map(|team| {
                let numbers = [
                    f64::from(team.rating),
                    f64::from(team.rating_new),
                    f64::from(team.rating_mmr),
                    f64::from(team.size),
                ];
                (team.name.clone(), numbers)
            })
    };
    // VERIFIED (answer 651f): a missing team gives nil and four zeros.
    let (name, numbers) = found.unwrap_or_default();
    let name = match name.as_str() {
        "" => Val::Nil,
        name => create_string(state, name),
    };
    state.push(name);
    for number in numbers {
        state.push(Val::Num(number));
    }
    Ok(5)
}

/// `GetBattlegroundPoints([side])`: two counters, both 0 without a battle in progress. The simulator
/// has no such counters.
#[cfg(modern_retail_api)]
fn battleground_points(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..2 {
        state.push(Val::Num(0.0));
    }
    Ok(2)
}

/// `GetBattlefieldScore(index)` counts the rows of the selected tab.
fn score(state: &mut LuaState) -> LuaResult<u32> {
    let index = row_index(state, 1)?;
    let Some((texts, numbers)) = borrow_state(state)?
        .scoreboard
        .visible_scores()
        .nth(index)
        .map(score_values)
    else {
        return Ok(0);
    };
    let [name, race, class, class_token] = texts.map(|text| create_string(state, &text));
    let [
        killing_blows,
        honorable_kills,
        deaths,
        honor_gained,
        faction,
        rank,
        damage_done,
        healing_done,
        rating_change,
        prematch_mmr,
    ] = numbers.map(Val::Num);
    let values = [
        name,
        killing_blows,
        honorable_kills,
        deaths,
        honor_gained,
        faction,
        rank,
        race,
        class,
        class_token,
        damage_done,
        healing_done,
        rating_change,
        prematch_mmr,
    ];
    for value in values {
        state.push(value);
    }
    Ok(values.len() as u32)
}

fn score_values(row: &Score) -> ([String; 4], [f64; 10]) {
    let texts = [&row.name, &row.race_name, &row.class_name, &row.class_token].map(String::clone);
    let numbers = [
        f64::from(row.killing_blows),
        f64::from(row.honorable_kills),
        f64::from(row.deaths),
        f64::from(row.honor_gained),
        f64::from(row.faction),
        f64::from(row.rank),
        row.damage_done as f64,
        row.healing_done as f64,
        f64::from(row.rating_change),
        f64::from(row.prematch_mmr),
    ];
    (texts, numbers)
}

/// `GetBattlefieldStatData(index, column)`: a player without this statistic has 0.
fn stat_data(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_index(state, 1)?;
    let column = row_index(state, 2)?;
    let value = {
        let sim = borrow_state(state)?;
        let board = &sim.scoreboard;
        board
            .visible_scores()
            .nth(row)
            .zip(board.stat_columns.get(column))
            .map(|(row, column)| row.stat_value(column))
    };
    state.push(value.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn count_stats(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.scoreboard.stat_columns.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetBattlefieldStatInfo(column)`: text, icon, tooltip. A column without an icon has "".
fn stat_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = row_index(state, 1)?;
    let texts = borrow_state(state)?
        .scoreboard
        .stat_columns
        .get(index)
        .map(|column| [&column.name, &column.icon, &column.tooltip].map(String::clone));
    let Some(texts) = texts else {
        return Ok(0);
    };
    for text in &texts {
        let text = create_string(state, text);
        state.push(text);
    }
    Ok(3)
}
