//! Rated PvP observations: personal spec summaries and inspected GUID replies.

use std::collections::HashMap;

use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;

#[derive(Debug, Default)]
pub(crate) struct RatingObservations {
    inspected: HashMap<String, HashMap<u32, GameRecord>>,
    /// Mists has no honor-reply model; the inspect selection lives here.
    #[cfg(feature = "client-mists")]
    pub(crate) selected_guid: Option<String>,
    #[cfg(feature = "client-mists")]
    pub(crate) replied_guid: Option<String>,
    #[cfg(feature = "client-retail")]
    shuffle: Option<SpecStats>,
    #[cfg(feature = "client-retail")]
    blitz: Option<SpecStats>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GameRecord {
    pub rating: u32,
    pub played: u32,
    pub won: u32,
    pub weekly_played: u32,
    pub weekly_won: u32,
    pub rounds_played: u32,
    pub rounds_won: u32,
}

// R88h150 verified these indices in the Retail 70688 shared bracket store.
const RATED_BG: u32 = 4;
const SOLO_SHUFFLE: u32 = 7;
const BG_BLITZ: u32 = 9;

#[cfg(feature = "client-retail")]
#[derive(Clone, Copy, Debug)]
struct SpecStats {
    weekly_spec: u32,
    weekly_count: u32,
    season_spec: u32,
    season_count: u32,
}

#[cfg(feature = "client-retail")]
pub(super) fn register_personal(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetPersonalRatedSoloShuffleSpecStats",
        shuffle_stats,
    )?;
    table_set_rust_fn_static(state, ns, "GetPersonalRatedBGBlitzSpecStats", blitz_stats)
}

pub(crate) fn register_inspected(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        ("GetInspectRatedBGData", rated_bg as RustFn),
        ("GetInspectRatedSoloShuffleData", inspected_shuffle),
        ("GetInspectRatedBGBlitzData", inspected_blitz),
    ] {
        // Mists `PaperDollInfoDocumentation.lua` has only the rated battleground read.
        let mists = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Mists;
        if !mists || name == "GetInspectRatedBGData" {
            table_set_rust_fn_static(state, ns, name, function)?;
        }
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetInspectRatings", supply_inspected)?;
    #[cfg(feature = "client-retail")]
    let builder = builder.set_function("SetRatedPvpSpecStats", supply_stats)?;
    Ok(builder)
}

fn supply_inspected(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let guid = existing_guid_for_unit(&*borrow_state(state)?, &unit)
        .ok_or_else(|| runtime_error("SetInspectRatings: expected an existing unit"))?;
    let json = String::from_stack(state, 2)?;
    let record: HashMap<u32, GameRecord> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetInspectRatings: {error}")))?;
    if record.keys().any(|index| !valid_bracket(*index)) {
        return Err(runtime_error("SetInspectRatings: bracket must be 1–9"));
    }
    borrow_state_mut(state)?
        .pvp_ratings
        .inspected
        .insert(guid, record);
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn supply_stats(state: &mut LuaState) -> LuaResult<u32> {
    let shuffle = read_stats(state, 1)?;
    let blitz = read_stats(state, 5)?;
    let mut sim = borrow_state_mut(state)?;
    sim.pvp_ratings.shuffle = shuffle;
    sim.pvp_ratings.blitz = blitz;
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn read_stats(state: &mut LuaState, index: i32) -> LuaResult<Option<SpecStats>> {
    let Some(weekly_spec) = Option::<u32>::from_stack(state, index)? else {
        return Ok(None);
    };
    Ok(Some(SpecStats {
        weekly_spec,
        weekly_count: u32::from_stack(state, index + 1)?,
        season_spec: u32::from_stack(state, index + 2)?,
        season_count: u32::from_stack(state, index + 3)?,
    }))
}

pub(crate) fn valid_bracket(bracket: u32) -> bool {
    (1..=BG_BLITZ).contains(&bracket)
}

pub(crate) fn arena_record(state: &mut LuaState, bracket: u32) -> LuaResult<GameRecord> {
    let sim = borrow_state(state)?;
    #[cfg(not(feature = "client-mists"))]
    let selected = &sim.inspect_honor.selected_guid;
    #[cfg(feature = "client-mists")]
    let selected = &sim.pvp_ratings.selected_guid;
    Ok(selected
        .as_ref()
        .and_then(|guid| sim.pvp_ratings.inspected.get(guid))
        .and_then(|ratings| ratings.get(&bracket))
        .copied()
        .unwrap_or_default())
}

fn rated_bg(state: &mut LuaState) -> LuaResult<u32> {
    let row = arena_record(state, RATED_BG)?;
    push_numbers(
        state,
        &[
            ("rating", row.rating),
            ("played", row.played),
            ("won", row.won),
        ],
    )
}

fn inspected_shuffle(state: &mut LuaState) -> LuaResult<u32> {
    let row = arena_record(state, SOLO_SHUFFLE)?;
    push_match(state, row)
}

fn inspected_blitz(state: &mut LuaState) -> LuaResult<u32> {
    let row = arena_record(state, BG_BLITZ)?;
    push_match(state, row)
}

fn push_match(state: &mut LuaState, row: GameRecord) -> LuaResult<u32> {
    push_numbers(
        state,
        &[
            ("rating", row.rating),
            ("gamesPlayed", row.played),
            ("gamesWon", row.won),
            ("roundsPlayed", row.rounds_played),
            ("roundsWon", row.rounds_won),
        ],
    )
}

#[cfg(feature = "client-retail")]
fn shuffle_stats(state: &mut LuaState) -> LuaResult<u32> {
    let row = borrow_state(state)?.pvp_ratings.shuffle;
    push_stats(
        state,
        row,
        "weeklyMostPlayedSpecRounds",
        "seasonMostPlayedSpecRounds",
    )
}

#[cfg(feature = "client-retail")]
fn blitz_stats(state: &mut LuaState) -> LuaResult<u32> {
    let row = borrow_state(state)?.pvp_ratings.blitz;
    push_stats(
        state,
        row,
        "weeklyMostPlayedSpecGames",
        "seasonMostPlayedSpecGames",
    )
}

#[cfg(feature = "client-retail")]
fn push_stats(
    state: &mut LuaState,
    row: Option<SpecStats>,
    weekly: &str,
    season: &str,
) -> LuaResult<u32> {
    let Some(row) = row else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_numbers(
        state,
        &[
            ("weeklyMostPlayedSpecID", row.weekly_spec),
            (weekly, row.weekly_count),
            ("seasonMostPlayedSpecID", row.season_spec),
            (season, row.season_count),
        ],
    )
}

fn push_numbers(state: &mut LuaState, fields: &[(&str, u32)]) -> LuaResult<u32> {
    let table = create_table(state);
    for &(name, number) in fields {
        table_set(state, table, name, Val::Num(number.into()));
    }
    state.push(table);
    Ok(1)
}
