//! Commentator series and SavedVariables-compatible history.
use super::publish;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct History {
    series: Vec<Series>,
    pub(super) team_directory: Vec<DirectoryEntry>,
    pub(super) override_name_directory: Vec<NameEntry>,
}

#[derive(Debug, Serialize, Clone)]
struct Series {
    teams: [Team; 2],
}

#[derive(Debug, Serialize, Clone)]
struct Team {
    name: String,
    score: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DirectoryEntry {
    pub(super) player_name: String,
    pub(super) team_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NameEntry {
    pub(super) original_name: String,
    pub(super) new_name: String,
}

pub(super) fn register(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        ("GetCommentatorHistory", get_history as rilua::RustFn),
        ("SetCommentatorHistory", set_history),
        ("GetOrCreateSeries", get_or_create_series),
        ("SetSeriesScore", set_series_score),
        ("SetSeriesScores", set_series_scores),
        ("ResetSeriesScores", reset_series_scores),
        ("GetPlayerOverrideName", get_override_name),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn get_history(state: &mut LuaState) -> LuaResult<u32> {
    let record = serde_json::to_value(&borrow_state(state)?.commentator_match.history)
        .map_err(|error| runtime_error(error.to_string()))?;
    publish(state, &record)
}

fn set_history(state: &mut LuaState) -> LuaResult<u32> {
    let table = stack_val(state, 1);
    let history = History {
        series: read_array(state, table, "series", read_series)?,
        team_directory: read_array(state, table, "teamDirectory", read_directory_entry)?,
        override_name_directory: read_array(
            state,
            table,
            "overrideNameDirectory",
            read_name_entry,
        )?,
    };
    borrow_state_mut(state)?.commentator_match.history = history;
    Ok(0)
}

fn read_array<T>(
    state: &mut LuaState,
    parent: Val,
    field: &str,
    read: fn(&mut LuaState, Val) -> LuaResult<T>,
) -> LuaResult<Vec<T>> {
    let Val::Table(reference) = table_get(state, parent, field) else {
        return Err(runtime_error(format!("expected history array: {field}")));
    };
    let table = state.gc.tables.get(reference).expect("live history table");
    let rows: Vec<_> = (1..=table.array_len())
        .map(|index| table.get(Val::Num(index as f64), &state.gc.string_arena))
        .collect();
    rows.into_iter().map(|row| read(state, row)).collect()
}

fn read_text(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
    let value = table_get(state, row, key);
    if !matches!(value, Val::Str(_)) {
        return Err(runtime_error(format!("expected history string: {key}")));
    }
    val_to_string(state, value).ok_or_else(|| runtime_error("invalid history string"))
}

fn read_series(state: &mut LuaState, row: Val) -> LuaResult<Series> {
    let teams = read_array(state, row, "teams", read_team)?
        .try_into()
        .map_err(|_| runtime_error("expected two teams in commentator series"))?;
    Ok(Series { teams })
}

fn read_team(state: &mut LuaState, row: Val) -> LuaResult<Team> {
    let name = read_text(state, row, "name")?;
    let Val::Num(score) = table_get(state, row, "score") else {
        return Err(runtime_error("expected commentator score"));
    };
    if !score.is_finite() {
        return Err(runtime_error("expected finite commentator score"));
    }
    Ok(Team { name, score })
}

fn read_directory_entry(state: &mut LuaState, row: Val) -> LuaResult<DirectoryEntry> {
    Ok(DirectoryEntry {
        player_name: read_text(state, row, "playerName")?,
        team_name: read_text(state, row, "teamName")?,
    })
}

fn read_name_entry(state: &mut LuaState, row: Val) -> LuaResult<NameEntry> {
    Ok(NameEntry {
        original_name: read_text(state, row, "originalName")?,
        new_name: read_text(state, row, "newName")?,
    })
}

impl History {
    fn series_for(&mut self, first: String, second: String) -> &mut Series {
        let index = self.series.iter().position(|series| {
            let [left, right] = &series.teams;
            (left.name == first && right.name == second)
                || (left.name == second && right.name == first)
        });
        if let Some(index) = index {
            return &mut self.series[index];
        }
        self.series.push(Series {
            teams: [first, second].map(|name| Team { name, score: 0.0 }),
        });
        self.series.last_mut().expect("inserted series")
    }
}

fn team_names(state: &mut LuaState) -> LuaResult<(String, String)> {
    Ok((String::from_stack(state, 1)?, String::from_stack(state, 2)?))
}

fn get_or_create_series(state: &mut LuaState) -> LuaResult<u32> {
    let (first, second) = team_names(state)?;
    let record = serde_json::to_value(
        borrow_state_mut(state)?
            .commentator_match
            .history
            .series_for(first, second),
    )
    .map_err(|error| runtime_error(error.to_string()))?;
    publish(state, &record)
}

fn set_series_score(state: &mut LuaState) -> LuaResult<u32> {
    let (first, second) = team_names(state)?;
    let name = String::from_stack(state, 3)?;
    let score = f64::from_stack(state, 4)?;
    if !score.is_finite() || (name != first && name != second) {
        return Err(runtime_error("invalid commentator series score"));
    }
    let mut sim = borrow_state_mut(state)?;
    let series = sim.commentator_match.history.series_for(first, second);
    if let Some(team) = series.teams.iter_mut().find(|team| team.name == name) {
        team.score = score;
    }
    Ok(0)
}

fn set_series_scores(state: &mut LuaState) -> LuaResult<u32> {
    let (first, second) = team_names(state)?;
    let scores = [
        (first.clone(), f64::from_stack(state, 3)?),
        (second.clone(), f64::from_stack(state, 4)?),
    ];
    let mut sim = borrow_state_mut(state)?;
    let series = sim.commentator_match.history.series_for(first, second);
    for team in &mut series.teams {
        if let Some((_, score)) = scores.iter().find(|(name, _)| *name == team.name) {
            team.score = *score;
        }
    }
    Ok(0)
}

fn reset_series_scores(state: &mut LuaState) -> LuaResult<u32> {
    let (first, second) = team_names(state)?;
    let mut sim = borrow_state_mut(state)?;
    for team in &mut sim
        .commentator_match
        .history
        .series_for(first, second)
        .teams
    {
        team.score = 0.0;
    }
    Ok(0)
}

fn get_override_name(state: &mut LuaState) -> LuaResult<u32> {
    let original = String::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .commentator_match
        .history
        .override_name_directory
        .iter()
        .find(|entry| entry.original_name == original)
        .map(|entry| entry.new_name.clone());
    if let Some(name) = name {
        let value = crate::lua_api::methods::create_string(state, &name);
        state.push(value);
        return Ok(1);
    }
    Ok(0)
}
