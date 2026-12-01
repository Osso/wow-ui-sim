//! Supplied Camelot match snapshot and change notification for the scoreboard.

use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Team {
    name: String,
    size: u32,
    rating: i32,
    rating_new: i32,
    #[serde(rename = "ratingMMR")]
    rating_mmr: i32,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Score {
    name: String,
    guid: String,
    killing_blows: u32,
    honorable_kills: u32,
    deaths: u32,
    honor_gained: u32,
    faction: u32,
    race_name: String,
    gender: u32,
    class_name: String,
    class_token: String,
    damage_done: u64,
    healing_done: u64,
    rating: i32,
    rating_change: i32,
    #[serde(rename = "prematchMMR")]
    prematch_mmr: i32,
    mmr_change: i32,
    #[serde(rename = "postmatchMMR")]
    postmatch_mmr: i32,
    talent_spec: String,
    honor_level: u32,
    role_assigned: u32,
    stats: Vec<serde_json::Value>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Scoreboard {
    pub stage: u32,
    teams: [Team; 2],
    scores: Vec<Score>,
    stat_columns: Vec<serde_json::Value>,
    show_honorable_kills: bool,
    show_deaths: bool,
    affects_rating: bool,
    solo_rbg: bool,
    #[serde(skip)]
    faction: Option<u32>,
    #[serde(skip)]
    dirty: bool,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in QUERIES {
        table_set_rust_fn_static(state, ns, name, *function)?;
    }
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetNumBattlefieldScores", count_scores)?;
    table_set_rust_fn_static(state, global, "RequestBattlefieldScoreData", request_scores)?;
    table_set_rust_fn_static(
        state,
        global,
        "SetBattlefieldScoreFaction",
        set_score_faction,
    )
}

const QUERIES: &[(&str, rilua::RustFn)] = &[
    ("GetTeamInfo", team_info),
    ("GetScoreInfo", score_info),
    ("GetMatchPVPStatColumns", stat_columns),
    ("CanDisplayHonorableKills", |s| {
        push_policy(s, |m| m.scoreboard.show_honorable_kills)
    }),
    ("CanDisplayDeaths", |s| {
        push_policy(s, |m| m.scoreboard.show_deaths)
    }),
    ("DoesMatchOutcomeAffectRating", |s| {
        push_policy(s, |m| m.scoreboard.affects_rating)
    }),
    ("IsBrawlSoloRBG", |s| {
        push_policy(s, |m| m.pvp_match.brawl && m.scoreboard.solo_rbg)
    }),
    ("IsBrawlSoloShuffle", |s| {
        push_policy(s, |m| m.pvp_match.brawl && m.pvp_match.solo_shuffle)
    }),
];

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetBattlefieldScoreboard", supply_scoreboard)
}

fn supply_scoreboard(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let mut scoreboard: Scoreboard = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetBattlefieldScoreboard: {error}")))?;
    if scoreboard.stage > 5 || scoreboard.scores.iter().any(|row| row.faction > 1) {
        return Err(runtime_error(
            "SetBattlefieldScoreboard: invalid PvPMatchState or faction index",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    scoreboard.dirty = true;
    scoreboard.faction = sim.scoreboard.faction;
    sim.pvp_match_active = (1..5).contains(&scoreboard.stage);
    sim.scoreboard = scoreboard;
    Ok(0)
}

fn push_policy(state: &mut LuaState, predicate: fn(&SimState) -> bool) -> LuaResult<u32> {
    let value = predicate(&*borrow_state(state)?);
    state.push(Val::Bool(value));
    Ok(1)
}

fn team_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let value = {
        let sim = borrow_state(state)?;
        if !super::on_pvp_map(&sim) {
            return Ok(0);
        }
        encode_row(sim.scoreboard.teams.get(index))?
    };
    push_record(state, &value)
}

fn score_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = (u32::from_stack(state, 1)? as usize).wrapping_sub(1);
    let value = {
        let sim = borrow_state(state)?;
        encode_row(sim.scoreboard.visible_scores().nth(index))?
    };
    push_record(state, &value)
}

fn stat_columns(state: &mut LuaState) -> LuaResult<u32> {
    let value = serde_json::Value::Array(borrow_state(state)?.scoreboard.stat_columns.clone());
    push_record(state, &value)
}

fn encode_row<T: Serialize>(row: Option<&T>) -> LuaResult<serde_json::Value> {
    serde_json::to_value(row)
        .map_err(|error| runtime_error(format!("build scoreboard row: {error}")))
}

fn push_record(state: &mut LuaState, value: &serde_json::Value) -> LuaResult<u32> {
    let value = allocate_lua_value_from_json(state, value);
    state.push(value);
    Ok(1)
}

impl Scoreboard {
    fn visible_scores(&self) -> impl Iterator<Item = &Score> {
        self.scores
            .iter()
            .filter(|row| self.faction.is_none_or(|team| team == row.faction))
    }
}

fn set_score_faction(state: &mut LuaState) -> LuaResult<u32> {
    let faction = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.scoreboard.faction = match faction {
        0 | 1 => Some(faction as u32),
        _ => None,
    };
    Ok(0)
}

fn count_scores(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.scoreboard.visible_scores().count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn request_scores(state: &mut LuaState) -> LuaResult<u32> {
    let dirty = std::mem::take(&mut borrow_state_mut(state)?.scoreboard.dirty);
    if dirty {
        dispatch_event_now(state, "UPDATE_BATTLEFIELD_SCORE", &[])?;
    }
    Ok(0)
}
