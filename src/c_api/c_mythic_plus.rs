//! `C_MythicPlus` probe surface backed by `SimState.mythic_plus`.
//!
//! Migrates 11 entries off the namespace stub tables:
//!
//! - `GetCurrentAffixes()` — returns array of `{id, seasonID}` tables.
//! - `GetCurrentSeason()` — returns the current season id number.
//! - `GetRunHistory(includePrev, includeIncomplete, currentSeasonOnly)` —
//!   returns array of `MythicPlusRunInfo` tables.
//! - `GetSeasonBestAffixScoreInfoForMap(mapID)` — returns affixScores
//!   array + bestOverAllScore, or nothing if no data.
//! - `GetWeeklyChestRewardLevel()` — the best level of the week, then its item level, the item level
//!   and the level of the next step from `A_Admin.SetActivityCatalog`; zeros without a run and on the Classic clients.
//! - `GetOwnedKeystoneLevel()` — returns the level from the player's keystone
//!   context, or nothing when that context is absent.
//! - `GetOwnedKeystoneChallengeMapID()` — returns the challenge map ID from
//!   the player's keystone context, or nothing when that context is absent.
//! - `GetOwnedKeystoneMapID()` — inferred lookup from the owned challenge-mode
//!   ID through the generated MapChallengeMode table; returns nothing for no
//!   key or an unmapped challenge ID.
//! - `GetWeeklyBestForMap(mapChallengeModeID)` — returns
//!   durationSec, level, completionDate=nil, fraction=0, affixIDs={},
//!   members={}, or nothing if no data.
//! - `IsMythicPlusActive()` — returns the `season_active` bool.
//! - `IsWeeklyRewardAvailable()` — returns the `is_weekly_reward_available` bool.
//! - `RequestCurrentAffixes()` / `RequestMapInfo()` / `RequestRewards()` — queue inferred response events.
//! - `C_ChallengeMode.GetMapTable()` — season-filtered tracked rows for display-season
//!   profiles; other profiles retain seeded legacy challenge-map rows.
//! - `C_ChallengeMode.GetMapUIInfo()` — returns supplied challenge-map metadata
//!   for display-season profiles and seeded metadata elsewhere.

use std::time::Duration;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod score_links;

use super::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
#[cfg(not(feature = "retail-12-0-7"))]
use crate::lua_api::state::MythicPlusWeeklyBest;
#[cfg(classic_client_api)]
use crate::lua_api::state::{MythicPlusRun, SimState};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const AFFIX_NAMES: &[(i32, &str)] = &[
    (2, "Skittish"),
    (3, "Volcanic"),
    (4, "Necrotic"),
    (5, "Teeming"),
    (6, "Raging"),
    (7, "Bolstering"),
    (8, "Sanguine"),
    (9, "Tyrannical"),
    (10, "Fortified"),
    (11, "Bursting"),
    (12, "Grievous"),
    (13, "Explosive"),
    (14, "Quaking"),
    (120, "Awakened"),
    (121, "Prideful"),
    (122, "Inspiring"),
    (123, "Spiteful"),
    (124, "Storming"),
    (147, "Xal'atath's Guile"),
    (148, "Xal'atath's Bargain: Ascendant"),
    (152, "Challenger's Peril"),
    (158, "Xal'atath's Bargain: Voidbound"),
    (159, "Xal'atath's Bargain: Oblivion"),
    (160, "Xal'atath's Bargain: Devour"),
    (162, "Xal'atath's Bargain: Pulsar"),
];

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = super::c_dungeon_score_rarity::register_admin(builder)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = score_links::register_admin(builder)?;
    if uses_tracked_season_maps() {
        builder
            .set_function("SetCurrentDisplaySeasonID", set_display_season_id)?
            .set_function(
                "SetCurrentDisplaySeasonExpansion",
                set_display_season_expansion,
            )?
            .set_function("SetMythicPlusTitleSeason", set_title_season)
    } else {
        Ok(builder)
    }
}

fn set_display_season_id(state: &mut LuaState) -> LuaResult<u32> {
    let season_id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.mythic_plus.display_season_id = season_id;
    Ok(0)
}

pub(crate) fn register_mythic_plus_surface(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetAffixInfo", get_affix_info)?;
    let ns = ensure_namespace(state, "C_MythicPlus")?;
    register_mythic_plus_probe_handlers(state, ns)?;
    register_mythic_plus_status_handlers(state, ns)?;
    register_mythic_plus_request_handlers(state, ns)?;
    register_challenge_mode_surface(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    score_links::register(state)?;
    if uses_display_seasons() {
        table_set_rust_fn_static(state, ns, "GetCurrentUIDisplaySeason", get_ui_season_number)?;
        register_season_surface(state)?;
    }
    Ok(())
}

fn register_season_surface(state: &mut LuaState) -> LuaResult<()> {
    let seasons = ensure_namespace(state, "C_SeasonInfo")?;
    table_set_rust_fn_static(
        state,
        seasons,
        "GetCurrentDisplaySeasonExpansion",
        get_display_season_expansion,
    )?;
    table_set_rust_fn_static(
        state,
        seasons,
        "GetCurrentDisplaySeasonID",
        get_current_display_season_id,
    )?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            seasons,
            "GetTimeUntilCurrentPVPSeasonEnd",
            pvp_season_remaining,
        )?;
    }
    Ok(())
}

// Forever 70707 SeasonInfoDocumentation.lua:29–37. Camelot PVPRankFrame.lua:80–87
// explicitly handles zero when the server season end is unknown.
#[cfg(modern_retail_api)]
fn pvp_season_remaining(state: &mut LuaState) -> LuaResult<u32> {
    let host = borrow_state(state)?;
    let elapsed = host.clock_elapsed().as_secs_f64();
    let remaining = host
        .forever_startup
        .pvp_season_end_elapsed
        .map_or(0.0, |end| (end - elapsed).max(0.0));
    drop(host);
    state.push(Val::Num(remaining));
    Ok(1)
}

fn uses_display_seasons() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

fn uses_tracked_season_maps() -> bool {
    crate::client_profile::ACTIVE.uses_tracked_season_maps()
}

fn set_title_season(state: &mut LuaState) -> LuaResult<u32> {
    let expansion = i32::from_stack(state, 1)?;
    let season = Option::<i32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.player_expansion_level = expansion;
    sim.mythic_plus.ui_season_number = season;
    Ok(0)
}

fn get_ui_season_number(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.mythic_plus.ui_season_number;
    state.push(season.map_or(Val::Nil, |number| Val::Num(f64::from(number))));
    Ok(1)
}

fn get_current_display_season_id(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.mythic_plus.display_season_id;
    state.push(Val::Num(f64::from(season)));
    Ok(1)
}

fn register_mythic_plus_probe_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_mythic_plus_season_handlers(state, ns)?;
    register_mythic_plus_score_handlers(state, ns)?;
    register_mythic_plus_keystone_level_handler(state, ns)?;
    register_mythic_plus_keystone_map_handlers(state, ns)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    register_mythic_plus_weekly_best_handler(state, ns)?;
    Ok(())
}

fn register_mythic_plus_season_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetCurrentAffixes", get_current_affixes)?;
    table_set_rust_fn_static(state, ns, "GetCurrentSeason", get_current_season)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    table_set_rust_fn_static(state, ns, "GetRunHistory", get_run_history)?;
    #[cfg(feature = "retail-12-0-7")]
    crate::c_api::c_mythic_plus_calendar::register(state, ns)?;
    // MythicPlusInfoDocumentation.lua:172 (Forever). INFERRED: reuse the
    // calendar producer and supplied season-best model on Forever.
    #[cfg(feature = "client-wowforever")]
    crate::c_api::c_mythic_plus_calendar::register_season_best(state, ns)?;
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, ns, "GetSeasonTimesForMap", get_season_times_for_map)?;
    Ok(())
}

fn register_mythic_plus_score_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetSeasonBestAffixScoreInfoForMap",
        get_season_best_affix_score_info_for_map,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetWeeklyChestRewardLevel",
        get_weekly_chest_reward_level,
    )?;
    Ok(())
}

fn register_mythic_plus_keystone_level_handler(
    state: &mut LuaState,
    ns: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetOwnedKeystoneLevel", get_owned_keystone_level)?;
    Ok(())
}

fn register_mythic_plus_keystone_map_handlers(
    state: &mut LuaState,
    ns: GcRef<Table>,
) -> LuaResult<()> {
    // MythicPlusInfoDocumentation.lua:76-84 (Retail, PTR, Forever) and 75-83
    // (Mists, Era, Anniversary); Wrath pins no generated documentation.
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Wrath
    ) {
        table_set_rust_fn_static(
            state,
            ns,
            "GetOwnedKeystoneChallengeMapID",
            get_owned_keystone_challenge_map_id,
        )?;
        // MythicPlusInfoDocumentation.lua:96-103; Wrath pins no declaration.
        table_set_rust_fn_static(
            state,
            ns,
            "GetOwnedKeystoneMapID",
            get_owned_keystone_map_id,
        )?;
    }
    Ok(())
}

#[cfg(not(feature = "retail-12-0-7"))]
fn register_mythic_plus_weekly_best_handler(
    state: &mut LuaState,
    ns: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetWeeklyBestForMap", get_weekly_best_for_map)?;
    Ok(())
}

fn register_mythic_plus_status_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "IsMythicPlusActive", is_mythic_plus_active)?;
    #[cfg(not(feature = "retail-12-0-0"))]
    table_set_rust_fn_static(
        state,
        ns,
        "IsWeeklyRewardAvailable",
        is_weekly_reward_available,
    )?;
    Ok(())
}

fn register_mythic_plus_request_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // The native lists of every client but Wrath have the three names.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(state, ns, "RequestCurrentAffixes", request_current_affixes)?;
        table_set_rust_fn_static(state, ns, "RequestMapInfo", request_map_info)?;
        table_set_rust_fn_static(state, ns, "RequestRewards", request_rewards)?;
    }
    Ok(())
}

fn register_challenge_mode_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_ChallengeMode")?;
    register_challenge_map_handlers(state, ns)?;
    #[cfg(not(feature = "client-mists"))]
    register_challenge_reward_handlers(state, ns)?;
    register_challenge_request_handlers(state, ns)?;
    Ok(())
}

fn register_challenge_map_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_challenge_map_table(state, ns)?;
    table_set_rust_fn_static(state, ns, "GetAffixInfo", get_affix_info)?;
    #[cfg(feature = "client-mists")]
    crate::c_api::challenge_run::medals::register(state, ns)?;
    #[cfg(not(feature = "client-mists"))]
    register_flat_medals(state, ns)?;
    Ok(())
}

#[cfg(not(feature = "client-mists"))]
fn register_flat_medals(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetChallengeBestTime",
        challenge_get_challenge_best_time,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetChallengeModeMapTimes",
        challenge_get_challenge_mode_map_times,
    )?;
    table_set_rust_fn_static(state, ns, "GetNumMedals", challenge_get_num_medals)?;
    Ok(())
}

fn register_challenge_map_table(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(state, ns, "GetMapTable", challenge_get_map_table)?;
        table_set_rust_fn_static(state, ns, "GetMapUIInfo", challenge_get_map_ui_info)?;
    } else if uses_tracked_season_maps() {
        table_set_rust_fn_static(
            state,
            ns,
            "GetMapTable",
            challenge_get_tracked_season_map_table,
        )?;
        crate::c_api::challenge_run::register_map_ui_info(state, ns)?;
    } else {
        crate::c_api::challenge_run::register_maps(state, ns)?;
    }
    Ok(())
}

#[cfg(not(feature = "client-mists"))]
fn register_challenge_reward_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetChallengeMapRewardInfo",
        challenge_get_challenge_map_reward_info,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetNumChallengeMapRewards",
        challenge_get_num_challenge_map_rewards,
    )?;
    Ok(())
}

fn register_challenge_request_handlers(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetLeaverPenaltyWarningTimeLeft",
        get_leaver_penalty_warning_time_left,
    )?;
    table_set_rust_fn_static(state, ns, "RequestLeaders", request_leaders)?;
    Ok(())
}

fn challenge_get_map_table(state: &mut LuaState) -> LuaResult<u32> {
    let maps = create_table(state);
    set_table_array(state, maps, 1, Val::Num(2.0));
    state.push(maps);
    Ok(1)
}

fn challenge_get_tracked_season_map_table(state: &mut LuaState) -> LuaResult<u32> {
    let season_id = borrow_state(state)?.mythic_plus.display_season_id as u32;
    let maps = create_table(state);
    state.push(maps);
    for (index, &(_, map_id)) in sim_data::mythic_plus_season_maps::MAPS
        .iter()
        .filter(|(display_season_id, _)| *display_season_id == season_id)
        .enumerate()
    {
        set_table_array(state, maps, index as i64 + 1, Val::Num(f64::from(map_id)));
    }
    Ok(1)
}

fn challenge_get_map_ui_info(state: &mut LuaState) -> LuaResult<u32> {
    let challenge_id = i32::from_stack(state, 1)?;
    let (name, map_id) = challenge_map_ui_info(challenge_id);
    let name = create_string(state, name);
    state.push(name);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(map_id as f64));
    Ok(6)
}

fn challenge_map_ui_info(challenge_id: i32) -> (&'static str, i32) {
    match challenge_id {
        2 => ("Temple of the Jade Serpent", 429),
        _ => ("Unknown Challenge", 0),
    }
}

#[cfg(not(feature = "client-mists"))]
fn challenge_get_challenge_best_time(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

/// INFERRED flat limits of the bronze, silver and gold medal.
#[cfg(not(feature = "client-mists"))]
const FLAT_MEDAL_SECONDS: [i32; 3] = [45 * 60, 30 * 60, 15 * 60];

#[cfg(not(feature = "client-mists"))]
fn challenge_get_challenge_mode_map_times(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    let times = create_table(state);
    for (medal, seconds) in (1..).zip(FLAT_MEDAL_SECONDS) {
        set_table_array(state, times, medal, Val::Num(f64::from(seconds)));
    }
    state.push(times);
    Ok(1)
}

#[cfg(not(feature = "client-mists"))]
fn challenge_get_challenge_map_reward_info(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(not(feature = "client-mists"))]
fn challenge_get_num_challenge_map_rewards(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

#[cfg(not(feature = "client-mists"))]
fn challenge_get_num_medals(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(FLAT_MEDAL_SECONDS.len() as f64));
    Ok(1)
}

// INFERRED R88ev (native evidence pending): no throttle; reply arrives later.
fn request_current_affixes(state: &mut LuaState) -> LuaResult<u32> {
    if !player_is_connected(state)? {
        return Ok(0);
    }
    defer_mythic_plus_event(
        state,
        dispatch_current_affixes_update,
        "Mythic+ current-affixes response event",
    )
}

// INFERRED R88ev (native evidence pending): enforce the saved-request cooldown.
fn request_map_info(state: &mut LuaState) -> LuaResult<u32> {
    if !admit_map_info_request(state)? {
        return Ok(0);
    }
    defer_mythic_plus_event(
        state,
        dispatch_map_info_update,
        "Mythic+ map info response event",
    )
}

fn admit_map_info_request(state: &mut LuaState) -> LuaResult<bool> {
    let (player_exists, now) = {
        let sim = borrow_state(state)?;
        (
            crate::lua_api::globals::group_queries::unit_exists_in_state(&sim, "player"),
            sim.clock_elapsed(),
        )
    };
    if !player_exists {
        return Ok(false);
    }
    let request_allowed = {
        let mut sim = borrow_state_mut(state)?;
        let elapsed = sim
            .mythic_plus
            .last_map_info_request_at
            .map_or(true, |last| {
                now.saturating_sub(last) > Duration::from_secs(60)
            });
        if elapsed {
            sim.mythic_plus.last_map_info_request_at = Some(now);
        }
        elapsed
    };
    if !request_allowed {
        return Ok(false);
    }
    player_is_connected(state)
}

// INFERRED R88ev (native evidence pending): no server send; retain the async event.
fn request_rewards(state: &mut LuaState) -> LuaResult<u32> {
    // The Classic clients do not have the event WEEKLY_REWARDS_UPDATE.
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(0);
    }
    defer_mythic_plus_event(
        state,
        dispatch_rewards_update,
        "Mythic+ rewards response event",
    )
}

fn player_is_connected(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(
        crate::lua_api::globals::group_queries::relationships::unit_is_connected_in_state(
            &sim, "player",
        ),
    )
}

fn defer_mythic_plus_event(
    state: &mut LuaState,
    dispatch: rilua::RustFn,
    label: &'static str,
) -> LuaResult<u32> {
    crate::lua_api::timer_layout::defer_rust_event(state, dispatch, label)?;
    Ok(0)
}

fn dispatch_current_affixes_update(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_mythic_plus_event(state, "MYTHIC_PLUS_CURRENT_AFFIX_UPDATE")
}

fn dispatch_map_info_update(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_mythic_plus_event(state, "CHALLENGE_MODE_MAPS_UPDATE")
}

/// INFERRED: the answer of the server comes later, as for the other requests.
fn request_leaders(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    defer_mythic_plus_event(
        state,
        dispatch_leaders_update,
        "challenge mode leaders response event",
    )
}

pub(crate) fn dispatch_leaders_update(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_mythic_plus_event(state, "CHALLENGE_MODE_LEADERS_UPDATE")
}

fn dispatch_rewards_update(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_mythic_plus_event(state, "WEEKLY_REWARDS_UPDATE")
}

fn dispatch_mythic_plus_event(state: &mut LuaState, event: &str) -> LuaResult<u32> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, event, &[])?;
    Ok(0)
}

fn get_affix_info(state: &mut LuaState) -> LuaResult<u32> {
    let affix_id = i32::from_stack(state, 1)?;
    let Some(name) = affix_name(affix_id) else {
        return Ok(0);
    };

    let name = create_string(state, name);
    let description = create_string(state, "");
    state.push(name);
    state.push(description);
    state.push(Val::Num(affix_icon(affix_id) as f64));
    Ok(3)
}

pub(crate) fn affix_name(affix_id: i32) -> Option<&'static str> {
    AFFIX_NAMES
        .iter()
        .find_map(|(id, name)| (*id == affix_id).then_some(*name))
}

fn affix_icon(affix_id: i32) -> i32 {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        return retail_affix_icon(affix_id).unwrap_or(0);
    }
    136243 + affix_id
}

// KeystoneAffix.csv, pinned Retail 12.1.5.70783. The fileDataID is not derived
// arithmetically from the affix ID.
const RETAIL_AFFIX_ICONS: &[(i32, i32)] = &[
    (1, 463570),
    (2, 135994),
    (3, 451169),
    (4, 1029009),
    (5, 136054),
    (6, 132345),
    (7, 132333),
    (8, 136124),
    (9, 236401),
    (10, 463829),
    (11, 1035055),
    (12, 132090),
    (13, 2175503),
    (14, 136025),
    (16, 2032223),
    (117, 2446016),
    (119, 237565),
    (120, 442737),
    (121, 3528307),
    (122, 135946),
    (123, 135945),
    (124, 136018),
    (128, 3528304),
    (129, 1394959),
    (130, 4038106),
    (131, 136177),
    (132, 1385910),
    (133, 458224),
    (134, 134412),
    (135, 0),
    (136, 298642),
    (137, 535593),
    (144, 1418495),
    (145, 132363),
    (146, 1391778),
    (147, 1723989),
    (148, 5976939),
    (152, 1052642),
    (153, 136224),
    (158, 4913234),
    (159, 1386548),
    (160, 5927657),
    (162, 4914669),
    (165, 4630413),
    (166, 348545),
    (167, 298656),
    (168, 796636),
    (169, 458243),
    (170, 970584),
    (178, 0),
];

fn retail_affix_icon(affix_id: i32) -> Option<i32> {
    RETAIL_AFFIX_ICONS
        .iter()
        .find_map(|&(id, icon)| (id == affix_id).then_some(icon))
}

fn get_current_affixes(state: &mut LuaState) -> LuaResult<u32> {
    let affixes = borrow_state(state)?.mythic_plus.current_affixes.clone();
    let array = create_table(state);
    for (i, affix) in affixes.into_iter().enumerate() {
        let entry = create_table(state);
        table_set(state, entry, "id", Val::Num(affix.id as f64));
        table_set(state, entry, "seasonID", Val::Num(affix.season_id as f64));
        set_table_array(state, array, i as i64 + 1, entry);
    }
    state.push(array);
    Ok(1)
}

fn get_current_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.mythic_plus.current_season;
    state.push(Val::Num(season as f64));
    Ok(1)
}

/// `SeasonTimeInfo` of the supplied runs, in milliseconds, or nothing without a run of the
/// challenge. The best time and the medal are those of the fastest run, completed or not. The
/// supplied runs are in the order of their dates, so the last one is the latest.
#[cfg(classic_client_api)]
fn get_season_times_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let challenge_id = i32::from_stack(state, 1)?;
    let times = {
        let sim = borrow_state(state)?;
        let season = sim.mythic_plus.current_season;
        let of_map = |run: &&MythicPlusRun| {
            run.map_challenge_mode_id == challenge_id && run.season == season
        };
        let runs = || sim.mythic_plus.run_history.iter().filter(of_map);
        let best = runs().min_by_key(|run| run.duration_sec);
        best.zip(runs().last()).map(|(best, last)| {
            (
                best.duration_sec,
                last.duration_sec,
                season_medal(&sim, best),
            )
        })
    };
    let Some((best, last, medal)) = times else {
        return Ok(0);
    };
    let info = create_table(state);
    table_set(state, info, "bestTime", Val::Num(f64::from(best) * 1000.0));
    table_set(state, info, "lastTime", Val::Num(f64::from(last) * 1000.0));
    table_set(state, info, "medal", Val::Num(f64::from(medal)));
    state.push(info);
    Ok(1)
}

#[cfg(feature = "client-mists")]
fn season_medal(sim: &SimState, best: &MythicPlusRun) -> i32 {
    sim.challenge_run.medal_of_run(best)
}

#[cfg(vanilla_client_api)]
fn season_medal(_sim: &SimState, best: &MythicPlusRun) -> i32 {
    let holds = |limit: &&i32| best.duration_sec <= **limit;
    FLAT_MEDAL_SECONDS.iter().filter(holds).count() as i32
}

#[cfg(not(feature = "retail-12-0-7"))]
fn get_run_history(state: &mut LuaState) -> LuaResult<u32> {
    // Args: includePreviousWeeks, includeIncompleteRuns, currentSeasonOnly
    // We ignore the filter args and return all seeded runs.
    let runs = borrow_state(state)?.mythic_plus.run_history.clone();
    let array = create_table(state);
    for (i, run) in runs.into_iter().enumerate() {
        let entry = create_table(state);
        table_set(
            state,
            entry,
            "mapChallengeModeID",
            Val::Num(run.map_challenge_mode_id as f64),
        );
        table_set(state, entry, "level", Val::Num(run.level as f64));
        table_set(state, entry, "completed", Val::Bool(run.completed));
        table_set(state, entry, "season", Val::Num(run.season as f64));
        table_set(state, entry, "runScore", Val::Num(run.run_score));
        table_set(state, entry, "thisWeek", Val::Bool(run.this_week));
        table_set(
            state,
            entry,
            "durationSec",
            Val::Num(run.duration_sec as f64),
        );
        // completionDate omitted (nil by default in Lua tables)
        set_table_array(state, array, i as i64 + 1, entry);
    }
    state.push(array);
    Ok(1)
}

#[cfg(not(feature = "retail-12-1-5"))]
fn get_season_best_affix_score_info_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let _map_id = i32::from_stack(state, 1)?;
    Ok(0)
}

// INFERRED (Retail MythicPlusInfoDocumentation.lua:154, MythicPlusInfoSharedDocumentation.lua:6):
// the supplied timed/untimed best snapshots provide score, level and tracked affix.
#[cfg(feature = "retail-12-1-5")]
fn get_season_best_affix_score_info_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let best = borrow_state(state)?
        .mythic_plus
        .season_best_per_map
        .get(&map_id)
        .cloned();
    let Some((timed, overtime)) = best else {
        return Ok(0);
    };
    push_season_affix_scores(state, [(timed, false), (overtime, true)])
}

#[cfg(feature = "retail-12-1-5")]
fn push_season_affix_scores(
    state: &mut LuaState,
    runs: [(Option<crate::lua_api::state::MythicPlusWeeklyBest>, bool); 2],
) -> LuaResult<u32> {
    let array = create_table(state);
    state.push(array);
    let mut overall: Option<f64> = None;
    let mut index = 1;
    for (run, over_time) in runs {
        let Some(run) = run.filter(|run| run.completion_date.is_some()) else {
            continue;
        };
        let Some(name) = run.affix_ids.iter().find_map(|&id| affix_name(id)) else {
            continue;
        };
        let row = season_affix_score_row(state, &run, name, over_time);
        set_table_array(state, array, index, row);
        index += 1;
        overall = Some(overall.map_or(run.score, |score| score.max(run.score)));
    }
    let Some(overall) = overall else {
        state.pop();
        return Ok(0);
    };
    state.push(Val::Num(overall));
    Ok(2)
}

#[cfg(feature = "retail-12-1-5")]
fn season_affix_score_row(
    state: &mut LuaState,
    best: &crate::lua_api::state::MythicPlusWeeklyBest,
    name: &str,
    overtime: bool,
) -> Val {
    let row = create_table(state);
    let name = create_string(state, name);
    table_set(state, row, "name", name);
    table_set(state, row, "score", Val::Num(best.score));
    table_set(state, row, "level", Val::Num(f64::from(best.level)));
    table_set(
        state,
        row,
        "durationSec",
        Val::Num(f64::from(best.duration_sec)),
    );
    table_set(state, row, "overTime", Val::Bool(overtime));
    row
}

fn get_weekly_chest_reward_level(state: &mut LuaState) -> LuaResult<u32> {
    let levels = {
        let sim = borrow_state(state)?;
        let weekly = sim.mythic_plus.weekly_best_per_map.values();
        let best = weekly.map(|best| best.level).max().unwrap_or(0);
        #[cfg(modern_retail_api)]
        let rewards = {
            let catalog = &sim.scenario_observations.activity_catalog;
            catalog.weekly_chest(best.unsigned_abs())
        };
        #[cfg(not(modern_retail_api))]
        let rewards = [0; 3];
        let [reward, next_reward, next_level] = rewards;
        [best.unsigned_abs(), reward, next_reward, next_level]
    };
    for level in levels {
        state.push(Val::Num(f64::from(level)));
    }
    Ok(4)
}

/// Retained key visible only while a player exists: the context search
/// starts from the current player, so absence publishes nothing without
/// clearing the supplied key (Q3, proved for Forever 70707). INFERRED:
/// the same gate applies on Retail, whose build was not reconstructed.
fn visible_owned_keystone(
    state: &LuaState,
) -> LuaResult<Option<crate::lua_api::state::OwnedKeystone>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .player
        .present
        .then_some(sim.mythic_plus.owned_keystone)
        .flatten())
}

/// The client reader searches the player's keystone context and publishes the
/// level of its keystone field, or integer `0` when the context carries no such
/// field (Q3 decomp, proved). With no player, or with no qualifying entry, the
/// context is absent and the reader publishes nothing (Q3 decomp, proved).
fn get_owned_keystone_level(state: &mut LuaState) -> LuaResult<u32> {
    let Some(keystone) = visible_owned_keystone(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(keystone.level as f64));
    Ok(1)
}

/// The client reader searches the player's keystone context for the entry that
/// carries the keystone field marker and publishes that entry's map ID, or
/// integer `0` when the context carries no such field (Q3 decomp, proved). With
/// no player, or with no qualifying entry, the context is absent and the reader
/// publishes nothing (Q3 decomp, proved). The reader never scans bag items.
fn get_owned_keystone_challenge_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(keystone) = visible_owned_keystone(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(keystone.challenge_map_id)));
    Ok(1)
}

/// INFERRED (best-guess, pending R88bp); data VERIFIED MapChallengeMode 70391.
fn get_owned_keystone_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(keystone) = visible_owned_keystone(state)? else {
        return Ok(0);
    };
    let Ok(challenge_id) = u32::try_from(keystone.challenge_map_id) else {
        return Ok(0);
    };
    let maps = sim_data::map_challenge_modes::MAPS;
    let Ok(index) = maps.binary_search_by_key(&challenge_id, |entry| entry.0) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(maps[index].1)));
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-7"))]
fn get_weekly_best_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let best: Option<MythicPlusWeeklyBest> = borrow_state(state)?
        .mythic_plus
        .weekly_best_per_map
        .get(&map_id)
        .cloned();
    let Some(b) = best else {
        // mayreturnnothing: no data for this map.
        return Ok(0);
    };
    state.push(Val::Num(b.duration_sec as f64));
    state.push(Val::Num(b.level as f64));
    state.push(Val::Nil); // completionDate nilable
    state.push(Val::Num(0.0)); // fraction
    let affix_ids = create_table(state);
    state.push(affix_ids);
    let members = create_table(state);
    state.push(members);
    Ok(6)
}

fn is_mythic_plus_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.mythic_plus.season_active;
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-0"))]
fn is_weekly_reward_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?.mythic_plus.is_weekly_reward_available;
    state.push(Val::Bool(available));
    Ok(1)
}

fn get_leaver_penalty_warning_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let deadline = sim.mythic_plus.leaver_warning_deadline;
    let now = sim.cached_clock_ms();
    let remaining_ms = if deadline == 0 {
        0
    } else {
        deadline.wrapping_sub(now) as i32
    };
    // VERIFIED R88h164: scale the positive signed difference in single precision.
    let seconds = remaining_ms.max(0) as f32 * 0.001;
    drop(sim);
    state.push(Val::Num(f64::from(seconds)));
    Ok(1)
}

fn set_display_season_expansion(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .mythic_plus
        .display_season_expansion = Option::<i32>::from_stack(state, 1)?;
    Ok(0)
}
fn get_display_season_expansion(state: &mut LuaState) -> LuaResult<u32> {
    let expansion = borrow_state(state)?.mythic_plus.display_season_expansion;
    state.push(expansion.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
