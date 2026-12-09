//! Supplied, expansion-local Mythic+ score link data.

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ScoreLinks {
    best_season: Option<SeasonScore>,
    maps: Vec<MapScore>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SeasonScore {
    score: f64,
    season: u32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MapScore {
    #[serde(rename = "mapChallengeModeID")]
    map_id: u32,
    level: u32,
    completed_in_time: u32,
    dungeon_score: f64,
    name: String,
}

// Forever 70707 ChallengeModeInfoDocumentation.lua:144–151 and
// MythicPlusInfoDocumentation.lua:188–196; INFERRED shared snapshot projection.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_ChallengeMode")?;
    table_set_rust_fn_static(state, ns, "GetMapScoreInfo", map_scores)?;
    let ns = ensure_namespace(state, "C_MythicPlus")?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetSeasonBestMythicRatingFromThisExpansion",
        season_score,
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMythicPlusScoreLinks", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let snapshot = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetMythicPlusScoreLinks: {error}")))?;
    borrow_state_mut(state)?.mythic_plus.score_links = snapshot;
    Ok(0)
}

fn season_score(state: &mut LuaState) -> LuaResult<u32> {
    let (score, season) = {
        let sim = borrow_state(state)?;
        let links = &sim.mythic_plus.score_links;
        match &links.best_season {
            Some(best) => (best.score, best.season),
            // INFERRED link projection (R88h242): ItemRef.lua needs both
            // positions filled before the map triples; a zero score hides
            // Previous High. This is not a native absent-best getter result.
            None if !links.maps.is_empty() => (0.0, 0),
            None => return Ok(0),
        }
    };
    state.push(Val::Num(score));
    state.push(Val::Num(f64::from(season)));
    Ok(2)
}

fn map_scores(state: &mut LuaState) -> LuaResult<u32> {
    let maps = borrow_state(state)?.mythic_plus.score_links.maps.clone();
    let result = create_table(state);
    for (i, map) in maps.iter().enumerate() {
        let row = encode_map(state, map);
        set_table_array(state, result, i as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn encode_map(state: &mut LuaState, map: &MapScore) -> Val {
    let row = create_table(state);
    for (field, value) in [
        ("mapChallengeModeID", f64::from(map.map_id)),
        ("level", f64::from(map.level)),
        ("completedInTime", f64::from(map.completed_in_time)),
        ("dungeonScore", map.dungeon_score),
    ] {
        table_set(state, row, field, Val::Num(value));
    }
    let name = create_string(state, &map.name);
    table_set(state, row, "name", name);
    row
}
