//! Achievement globals of Retail, PTR and Forever that no stock file calls (clean-room answer 651j).

use super::{achievement_ids_for_view, publish_search_result, search_achievements};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use std::cmp::Reverse;

/// VERIFIED: each list gives at most five IDs.
const LIST_LENGTH: usize = 5;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("ClearAchievementSearchString", clear_search),
    (
        "GetLatestCompletedComparisonAchievements",
        latest_comparison_achievements,
    ),
    ("GetLatestUpdatedStats", latest_stats),
    ("GetLatestUpdatedComparisonStats", latest_comparison_stats),
    (
        "GetNumComparisonCompletedAchievements",
        comparison_completed,
    ),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

/// VERIFIED: a query that is already empty is not searched again.
fn clear_search(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.achievement_search.query.is_empty() {
        return Ok(0);
    }
    search_achievements(state, String::new())?;
    publish_search_result(state)?;
    Ok(0)
}

fn push_ids(state: &mut LuaState, ids: Vec<i32>) -> LuaResult<u32> {
    let count = ids.len().min(LIST_LENGTH);
    for id in ids.into_iter().take(count) {
        state.push(Val::Num(id.into()));
    }
    Ok(count as u32)
}

fn latest_comparison_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let ids = latest_earned(&*borrow_state(state)?);
    push_ids(state, ids)
}

/// The newest achievements of the compared player first.
fn latest_earned(sim: &SimState) -> Vec<i32> {
    if sim.achievement_comparison_unit.is_none() {
        return Vec::new();
    }
    let data = &sim.achievement_comparison_data;
    let mut dated: Vec<_> = (data.earned.iter())
        .filter_map(|id| {
            let &(month, day, year) = data.completion_dates.get(id)?;
            Some((Reverse((year, month, day)), *id))
        })
        .collect();
    dated.sort_unstable();
    dated.into_iter().map(|(_, id)| id).collect()
}

/// The simulator has no time of the last change of a statistic, so the lowest IDs come first.
fn latest_stats(state: &mut LuaState) -> LuaResult<u32> {
    let ids = sorted(borrow_state(state)?.achievement_statistics.keys());
    push_ids(state, ids)
}

fn latest_comparison_stats(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let sim = borrow_state(state)?;
        match sim.achievement_comparison_unit {
            Some(_) => sorted(sim.achievement_comparison_data.statistics.keys()),
            None => Vec::new(),
        }
    };
    push_ids(state, ids)
}

fn sorted<'a>(ids: impl Iterator<Item = &'a i32>) -> Vec<i32> {
    let mut ids: Vec<_> = ids.copied().collect();
    ids.sort_unstable();
    ids
}

/// All achievements and those of the compared player, as `GetNumCompletedAchievements` counts them.
fn comparison_completed(state: &mut LuaState) -> LuaResult<u32> {
    let (total, completed) = {
        let sim = borrow_state(state)?;
        if sim.achievement_comparison_unit.is_none() {
            (0, 0)
        } else {
            let ids = achievement_ids_for_view(&sim, false);
            let earned = &sim.achievement_comparison_data.earned;
            let completed = ids.iter().filter(|id| earned.contains(id)).count();
            (ids.len(), completed)
        }
    };
    state.push(Val::Num(total as f64));
    state.push(Val::Num(completed as f64));
    Ok(2)
}
