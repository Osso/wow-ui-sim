//! Host-supplied match snapshot and change notification for the scoreboard.

use crate::c_api::helpers::{
    allocate_lua_value_from_json, read_untainted_signed32_argument, read_untainted_value,
};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, table_get, table_set, val_to_string,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::table_security::{wrap_host_secret_number, wrap_host_secret_string};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

mod classic_queries;

const REQUEST_INTERVAL: Duration = Duration::from_millis(5000);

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
    /// Rank of the old honor system, for `GetPVPRankInfo`; the classic clients only.
    #[serde(skip_serializing)]
    rank: u32,
    #[serde(skip_serializing)]
    contribution_points: u32,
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
    stats: Vec<Stat>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Stat {
    #[serde(rename = "pvpStatID")]
    pvp_stat_id: u32,
    pvp_stat_value: f64,
    order_index: u32,
    name: String,
    tooltip: String,
    icon_name: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct StatColumn {
    #[serde(rename = "pvpStatID")]
    pvp_stat_id: u32,
    #[serde(rename = "columnHeaderID")]
    column_header_id: u32,
    order_index: u32,
    name: String,
    tooltip_title: String,
    tooltip: String,
    /// Start of a texture path; the classic window adds the faction index.
    #[serde(skip_serializing)]
    icon: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct PersonalRatedInfo {
    personal_rating: u32,
    best_season_rating: u32,
    best_weekly_rating: u32,
    season_played: u32,
    season_won: u32,
    weekly_played: u32,
    weekly_won: u32,
    last_weeks_best_rating: u32,
    has_won_bracket_today: bool,
    tier: u32,
    ranking: Option<u32>,
    rounds_season_played: u32,
    rounds_season_won: u32,
    rounds_weekly_played: u32,
    rounds_weekly_won: u32,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Scoreboard {
    pub stage: u32,
    pub rated_deserter_penalty: bool,
    teams: [Team; 2],
    scores: Vec<Score>,
    stat_columns: Vec<StatColumn>,
    show_honorable_kills: bool,
    show_deaths: bool,
    affects_rating: bool,
    solo_rbg: bool,
    arena_skirmish: bool,
    arena_faction: Option<u32>,
    personal_rated_info: Option<PersonalRatedInfo>,
    #[serde(skip)]
    faction: Option<u32>,
    #[serde(skip)]
    last_request: Option<Instant>,
    /// The client has the scores of the finished match and asks no more.
    #[serde(skip)]
    has_final_scores: bool,
    #[serde(skip)]
    sort: Vec<(String, bool)>,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // VERIFIED: the classic clients declare only these queries of the match mode.
    let modern: &[(&str, rilua::RustFn)] = if ACTIVE.shares_retail_12_api() {
        QUERIES
    } else {
        &[]
    };
    for (name, function) in MODE_QUERIES.iter().chain(modern) {
        table_set_rust_fn_static(state, ns, name, *function)?;
    }
    register_globals(state)
}

pub(super) fn register_globals(state: &mut LuaState) -> LuaResult<()> {
    register_legacy(state)?;
    classic_queries::register(state)
}

fn register_legacy(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetNumBattlefieldScores", count_scores)?;
    table_set_rust_fn_static(state, global, "RequestBattlefieldScoreData", request_scores)?;
    table_set_rust_fn_static(
        state,
        global,
        "SetBattlefieldScoreFaction",
        set_score_faction,
    )?;
    // VERIFIED: PVPMatchTable.lua:35–41 and the classic WorldStateFrame.xml:24 for column clicks.
    table_set_rust_fn_static(state, global, "SortBattlefieldScoreData", sort_scores)?;
    // No stock file of 3.3.5 reads the other two.
    if ACTIVE != ClientProfile::Wrath {
        // VERIFIED: Retail PVPMatchResults.lua:115; Forever Camelot/PVPMatchResults.lua:67.
        table_set_rust_fn_static(state, global, "GetBattlefieldArenaFaction", arena_faction)?;
        table_set_rust_fn_static(state, global, "IsArenaSkirmish", arena_skirmish)?;
    }
    Ok(())
}

const QUERIES: &[(&str, rilua::RustFn)] = &[
    ("GetTeamInfo", team_info),
    ("GetScoreInfo", score_info),
    ("GetScoreInfoByPlayerGuid", score_info_by_guid),
    ("GetPVPActiveMatchPersonalRatedInfo", personal_rated_info),
    ("GetMatchPVPStatColumns", stat_columns),
    ("GetMatchPVPStatColumn", stat_column),
    ("CanDisplayHonorableKills", |s| {
        push_policy(s, |m| m.scoreboard.show_honorable_kills)
    }),
    ("CanDisplayDeaths", |s| {
        push_policy(s, |m| m.scoreboard.show_deaths)
    }),
    // INFERRED: each arena mode, a brawl too, counts as an arena match.
    ("IsMatchConsideredArena", |s| {
        push_policy(s, super::is_arena)
    }),
    ("IsRatedArena", |s| {
        push_policy(s, |m| is_rated(m) && super::is_arena(m))
    }),
    ("IsRatedBattleground", |s| {
        push_policy(s, |m| {
            is_rated(m) && super::is_battleground(m) && !is_solo_battleground(m)
        })
    }),
    ("DoesMatchOutcomeAffectRating", |s| {
        push_policy(s, |m| m.scoreboard.affects_rating)
    }),
];

/// INFERRED: a match that changes the rating is a rated one, and a brawl is never rated.
fn is_rated(sim: &SimState) -> bool {
    sim.scoreboard.affects_rating && !sim.pvp_match.brawl && super::on_pvp_map(sim)
}

fn is_solo_battleground(sim: &SimState) -> bool {
    sim.scoreboard.solo_rbg && super::is_battleground(sim)
}

const MODE_QUERIES: &[(&str, rilua::RustFn)] = &[
    // INFERRED: `PVPMatchUtil.ModeUsesPvpRatingTiers` asks for the solo battleground apart.
    ("IsRatedMap", |s| {
        push_policy(s, |m| is_rated(m) && !is_solo_battleground(m))
    }),
    ("IsRatedSoloRBG", |s| {
        push_policy(s, |m| is_rated(m) && is_solo_battleground(m))
    }),
    ("IsRatedSoloShuffle", |s| {
        push_policy(s, |m| {
            is_rated(m) && super::is_arena(m) && m.pvp_match.solo_shuffle
        })
    }),
    ("IsSoloRBG", |s| push_policy(s, is_solo_battleground)),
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
    let scoreboard: Scoreboard = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetBattlefieldScoreboard: {error}")))?;
    validate_snapshot(&scoreboard)?;
    let mut sim = borrow_state_mut(state)?;
    replace_snapshot(&mut sim, scoreboard);
    Ok(0)
}

fn validate_snapshot(scoreboard: &Scoreboard) -> LuaResult<()> {
    let invalid_faction = scoreboard.arena_faction.is_some_and(|faction| faction > 1)
        || scoreboard.scores.iter().any(|row| row.faction > 1);
    if scoreboard.stage > 5 || invalid_faction {
        return Err(runtime_error(
            "SetBattlefieldScoreboard: invalid PvPMatchState or faction index",
        ));
    }
    Ok(())
}

fn replace_snapshot(sim: &mut SimState, mut scoreboard: Scoreboard) {
    scoreboard.faction = sim.scoreboard.faction;
    scoreboard.last_request = sim.scoreboard.last_request;
    scoreboard.has_final_scores = sim.scoreboard.has_final_scores && scoreboard.is_complete();
    // PvPMatchState Waiting through PostRound are active; Complete is not.
    sim.pvp_match_active = (1..5).contains(&scoreboard.stage);
    if scoreboard.is_complete() {
        scoreboard.rated_deserter_penalty = false;
    }
    #[cfg(feature = "retail-12-1-5")]
    {
        sim.pvp_catalog.match_completed = scoreboard.is_complete();
    }
    *sim.scoreboard = scoreboard;
}

fn push_policy(state: &mut LuaState, predicate: fn(&SimState) -> bool) -> LuaResult<u32> {
    let value = predicate(&*borrow_state(state)?);
    state.push(Val::Bool(value));
    Ok(1)
}

fn arena_skirmish(state: &mut LuaState) -> LuaResult<u32> {
    push_policy(state, |sim| sim.scoreboard.arena_skirmish)
}

fn arena_faction(state: &mut LuaState) -> LuaResult<u32> {
    let faction = {
        let sim = borrow_state(state)?;
        sim.scoreboard
            .arena_faction
            .unwrap_or_else(|| player_faction(&sim))
    };
    state.push(Val::Num(faction.into()));
    Ok(1)
}

fn player_faction(sim: &SimState) -> u32 {
    // Original scoreboard indexes Horde at 0 and Alliance at 1.
    u32::from(!sim.player.is_horde())
}

#[cfg(modern_retail_api)]
pub(crate) fn active_match_state(state: &mut LuaState) -> LuaResult<u32> {
    let stage = borrow_state(state)?.scoreboard.stage;
    state.push(Val::Num(stage.into()));
    Ok(1)
}

fn team_info(state: &mut LuaState) -> LuaResult<u32> {
    let index =
        read_untainted_signed32_argument(state, 1, "GetTeamInfo", "faction index")? as usize;
    let value = {
        let sim = borrow_state(state)?;
        let team = super::on_pvp_map(&sim)
            .then(|| sim.scoreboard.teams.get(index))
            .flatten();
        encode_row(team)?
    };
    push_record(state, &value)
}

fn score_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_untainted_signed32_argument(state, 1, "GetScoreInfo", "score index")?;
    let index = (index as usize).wrapping_sub(1);
    let (value, active) = {
        let sim = borrow_state(state)?;
        let row = sim.scoreboard.visible_scores().nth(index);
        (encode_row(row)?, sim.pvp_match_active)
    };
    push_score(state, value, active)
}

fn score_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let (guid, _) = read_untainted_value(state, 1, "GetScoreInfoByPlayerGuid", "WOWGUID")?;
    let Val::Str(_) = guid else {
        return Err(runtime_error("GetScoreInfoByPlayerGuid: expected WOWGUID"));
    };
    let guid = val_to_string(state, guid)
        .ok_or_else(|| runtime_error("GetScoreInfoByPlayerGuid: expected WOWGUID"))?;
    let (value, active) = {
        let sim = borrow_state(state)?;
        let row = sim.scoreboard.scores.iter().find(|row| row.guid == guid);
        (encode_row(row)?, sim.pvp_match_active)
    };
    push_score(state, value, active)
}

fn personal_rated_info(state: &mut LuaState) -> LuaResult<u32> {
    let value = encode_row(borrow_state(state)?.scoreboard.personal_rated_info.as_ref())?;
    push_record(state, &value)
}

/// `GetMatchPVPStatColumn(pvpStatID)`: the documented result is nilable.
fn stat_column(state: &mut LuaState) -> LuaResult<u32> {
    let stat_id = read_untainted_signed32_argument(state, 1, "GetMatchPVPStatColumn", "pvpStatID")?;
    let value = {
        let sim = borrow_state(state)?;
        let mut columns = sim.scoreboard.stat_columns.iter();
        encode_row(columns.find(|column| i64::from(column.pvp_stat_id) == i64::from(stat_id)))?
    };
    push_record(state, &value)
}

fn stat_columns(state: &mut LuaState) -> LuaResult<u32> {
    let value = encode_row(Some(&borrow_state(state)?.scoreboard.stat_columns))?;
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

fn push_score(state: &mut LuaState, mut value: serde_json::Value, active: bool) -> LuaResult<u32> {
    if cfg!(feature = "retail-12-1-5") {
        if let Some(row) = value.as_object_mut() {
            row.remove("gender");
        }
    }
    let row = allocate_lua_value_from_json(state, &value);
    state.push(row);
    if active && matches!(row, Val::Table(_)) {
        mark_score_fields(state, row);
    }
    Ok(1)
}

// Retail PvpInfoDocumentation.lua:1846-1868 distinguishes NeverSecret fields.
fn mark_score_fields(state: &mut LuaState, row: Val) {
    for field in [
        "guid",
        "killingBlows",
        "honorableKills",
        "deaths",
        "honorGained",
        "damageDone",
        "healingDone",
        "rating",
        "ratingChange",
        "prematchMMR",
        "mmrChange",
        "postmatchMMR",
        "talentSpec",
        "roleAssigned",
    ] {
        mark_field(state, row, field);
    }
    if cfg!(feature = "retail-12-1-5") {
        mark_field(state, row, "honorLevel");
    }
    let stats = table_get(state, row, "stats");
    mark_stat_values(state, stats);
}

fn mark_stat_values(state: &mut LuaState, stats: Val) {
    let Val::Table(reference) = stats else {
        return;
    };
    let Some(table) = state.gc.tables.get(reference) else {
        return;
    };
    let count = table.len(&state.gc.string_arena);
    for index in 1..=count {
        let Some(table) = state.gc.tables.get(reference) else {
            return;
        };
        let row = table.get_int(index as i64);
        mark_field(state, row, "pvpStatValue");
    }
}

fn mark_field(state: &mut LuaState, row: Val, field: &str) {
    let value = table_get(state, row, field);
    let secret = match value {
        Val::Num(number) => wrap_host_secret_number(state, number),
        Val::Str(_) => {
            let text = val_to_string(state, value).expect("score field is a string");
            wrap_host_secret_string(state, &text)
        }
        _ => return,
    };
    table_set(state, row, field, secret);
}

impl Scoreboard {
    pub(super) fn is_complete(&self) -> bool {
        self.stage == 5 // PvPMatchState.Complete (R88h174)
    }

    /// Whether the server answers a request made `now`. Without a match its answer is UNKNOWN.
    fn accept_request(&mut self, now: Instant) -> bool {
        let too_early = self
            .last_request
            .is_some_and(|last| now.saturating_duration_since(last) < REQUEST_INTERVAL);
        if self.stage == 0 || self.has_final_scores || too_early {
            return false;
        }
        self.last_request = Some(now);
        self.has_final_scores = self.is_complete();
        true
    }

    /// Outside the match the client asks for scores again.
    pub(crate) fn leave_match(&mut self) {
        self.has_final_scores = false;
    }

    fn visible_scores(&self) -> impl Iterator<Item = &Score> {
        self.scores
            .iter()
            .filter(|row| self.faction.is_none_or(|team| team == row.faction))
    }
}

fn sort_scores(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        // Preserve Retail's existing live-score restriction. Camelot calls the
        // sorter from its active, original scoreboard.
        if cfg!(feature = "retail-12-1-5") && sim.pvp_match_active {
            return Ok(0);
        }
        let board = &mut sim.scoreboard;
        promote_sort_key(&mut board.sort, key);
        board
            .scores
            .sort_by(|a, b| compare_priorities(a, b, &board.sort, &board.stat_columns));
    }
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_SCORE", &[])?;
    Ok(0)
}

fn promote_sort_key(priorities: &mut Vec<(String, bool)>, key: String) {
    if priorities.is_empty() {
        // VERIFIED (R88h174): these are the tie priorities after selecting damage from reset.
        priorities.extend(
            [
                ("kills", false),
                ("deaths", false),
                ("cp", false),
                ("name", true),
            ]
            .map(|(column, ascending)| (column.to_owned(), ascending)),
        );
    }
    let position = priorities.iter().position(|(column, _)| *column == key);
    let ascending = match position {
        Some(0) => !priorities.remove(0).1,
        Some(index) => priorities.remove(index).1,
        None => matches!(key.as_str(), "name" | "team"),
    };
    priorities.insert(0, (key, ascending));
}

fn compare_priorities(
    a: &Score,
    b: &Score,
    priorities: &[(String, bool)],
    columns: &[StatColumn],
) -> std::cmp::Ordering {
    priorities
        .iter()
        .map(|(key, ascending)| {
            let order = compare_scores(a, b, key, columns);
            if *ascending { order } else { order.reverse() }
        })
        .find(|order| !order.is_eq())
        .unwrap_or(std::cmp::Ordering::Equal)
}

fn compare_scores(a: &Score, b: &Score, key: &str, columns: &[StatColumn]) -> std::cmp::Ordering {
    match key {
        "name" => a.name.cmp(&b.name),
        "class" => a.class_token.cmp(&b.class_token),
        "honorLevel" => a.honor_level.cmp(&b.honor_level),
        "kills" => a.killing_blows.cmp(&b.killing_blows),
        "hk" => a.honorable_kills.cmp(&b.honorable_kills),
        "deaths" => a.deaths.cmp(&b.deaths),
        // The classic honor column has this key.
        "cp" if cfg!(not(modern_retail_api)) => a.honor_gained.cmp(&b.honor_gained),
        "cp" => a.contribution_points.cmp(&b.contribution_points),
        "team" => a.faction.cmp(&b.faction),
        "damage" => a.damage_done.cmp(&b.damage_done),
        "healing" => a.healing_done.cmp(&b.healing_done),
        "mmrPre" | "preMatchMMR" => a.prematch_mmr.cmp(&b.prematch_mmr),
        "bgratingPre" => a.rating.cmp(&b.rating),
        "bgratingPost" => (a.rating as i64 + a.rating_change as i64)
            .cmp(&(b.rating as i64 + b.rating_change as i64)),
        "bgratingChange" => a.rating_change.cmp(&b.rating_change),
        _ => match classic_queries::sorted_stat_column(key, columns) {
            Some(column) => a.stat_value(column).total_cmp(&b.stat_value(column)),
            None => std::cmp::Ordering::Equal,
        },
    }
}

impl Score {
    fn stat_value(&self, column: &StatColumn) -> f64 {
        self.stats
            .iter()
            .find(|stat| stat.pvp_stat_id == column.pvp_stat_id)
            .map_or(0.0, |stat| stat.pvp_stat_value)
    }
}

fn set_score_faction(state: &mut LuaState) -> LuaResult<u32> {
    // The tab of all players passes -1, on the classic clients nil.
    let faction = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.scoreboard.faction = faction
        .and_then(|faction| u32::try_from(faction).ok())
        .filter(|faction| *faction <= 1);
    // VERIFIED (clean-room answer 458, Mists); INFERRED for Era, Anniversary and Wrath.
    if cfg!(not(modern_retail_api)) {
        dispatch_event_now(state, "UPDATE_BATTLEFIELD_SCORE", &[])?;
    }
    Ok(0)
}

fn count_scores(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.scoreboard.visible_scores().count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// VERIFIED (clean-room answer 458): the client drops a request that comes too early, and sends
/// the event after each answer. The answer of the simulator comes at once.
fn request_scores(state: &mut LuaState) -> LuaResult<u32> {
    let answered = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        sim.scoreboard.accept_request(now)
    };
    if answered {
        dispatch_event_now(state, "UPDATE_BATTLEFIELD_SCORE", &[])?;
    }
    Ok(0)
}
