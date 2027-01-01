//! PvP probe globals reading from `WorldState.pvp_*` plus seeded PvP
//! battleground info and `player.pvp_enabled`.
//!
//! Migrates 4 entries off `GLOBAL_FALSE_STUBS`:
//!
//! - `IsInActiveWorldPVP()`     — true when `world.pvp_type` is one of the
//!                                active-combat tokens (`"combat"`,
//!                                `"hostile"`, `"arena"`).
//! - `GetPVPDesired()`          — `player.pvp_enabled`.
//! - `C_PvP.GetWorldPVPAreaInfo(idx)`  — seeded battleground info table.
//! - `C_PvP.GetHolidayBGInfo()` — seeded random BG info table.
//! - `GetRandomBGInfo()`        — random BG table; default row when unseeded.
//! - `GetRandomEpicBGInfo()`    — random epic BG table; default row when unseeded.
//! - `GetNumBattlegroundTypes()` — rows of the battleground catalog.
//! - `GetBattlegroundInfo(idx)`  — the same rows as a tuple on the older clients.
//! - `SortBGList()`            — Mists and Wrath; the rows already have the native order.
//! - `C_PvP.GetLocklistMap(idx)` — mutable locklist slot lookup.
//! - `C_PvP.GetLocklistMapName(idx)` — locklist slot name lookup.
//! - `C_PvP.SetLocklistMap(mapID)` — append if absent.
//! - `C_PvP.ClearLocklistMap(mapID)` — remove matching entries. The world area, holiday
//!   and locklist members exist on the classic clients only.
//! - Classic honor stat globals — read from `PvpHonorState`.

#[cfg(not(modern_retail_api))]
use crate::c_api::c_pvp::catalog::BattlegroundInfo;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::strings::client_string;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::methods::{borrow_state_mut, create_string, create_table, table_set};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{PvpHonorState, RandomBGInfo, WorldPvpBattlegroundInfo};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::collections::HashSet;

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn is_in_active_world_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let active = {
        let st = borrow_state(state)?;
        matches!(st.world.pvp_type.as_str(), "combat" | "hostile" | "arena")
    };
    state.push(Val::Bool(active));
    Ok(1)
}

fn get_pvp_desired(state: &mut LuaState) -> LuaResult<u32> {
    let desired = borrow_state(state)?.player.pvp_enabled;
    state.push(Val::Bool(desired));
    Ok(1)
}

fn get_pvp_roles(state: &mut LuaState) -> LuaResult<u32> {
    let roles = borrow_state(state)?.lfg_roles.clone();
    state.push(Val::Bool(roles.tank));
    state.push(Val::Bool(roles.healer));
    state.push(Val::Bool(roles.dps));
    Ok(3)
}

fn set_pvp_roles(state: &mut LuaState) -> LuaResult<u32> {
    let tank = stack_bool(state, 1);
    let healer = stack_bool(state, 2);
    let dps = stack_bool(state, 3);
    let mut sim = borrow_state_mut(state)?;
    sim.lfg_roles.tank = tank;
    sim.lfg_roles.healer = healer;
    sim.lfg_roles.dps = dps;
    Ok(0)
}

fn stack_bool(state: &LuaState, index: i32) -> bool {
    matches!(stack_val(state, index), Val::Bool(true))
}

fn clear_battlemaster(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_personal_rated_info(state: &mut LuaState) -> LuaResult<u32> {
    let _bracket_index = stack_i32(state, 1).unwrap_or(0);
    state.push(Val::Num(0.0)); // rating
    state.push(Val::Num(0.0)); // seasonBest
    state.push(Val::Num(0.0)); // weeklyBest
    state.push(Val::Num(0.0)); // seasonPlayed
    state.push(Val::Num(0.0)); // seasonWon
    state.push(Val::Num(0.0)); // weeklyPlayed
    state.push(Val::Num(0.0)); // weeklyWon
    state.push(Val::Num(0.0)); // lastWeeksBest
    state.push(Val::Bool(false)); // hasWon
    state.push(Val::Nil); // pvpTier
    state.push(Val::Num(0.0)); // ranking
    state.push(Val::Num(0.0)); // roundsSeasonPlayed
    state.push(Val::Num(0.0)); // roundsSeasonWon
    state.push(Val::Num(0.0)); // roundsWeeklyPlayed
    state.push(Val::Num(0.0)); // roundsWeeklyWon
    Ok(15)
}

fn honor_system_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.pvp_honor.classic_honor_system_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn get_pvp_yesterday_stats(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED from the stock 3.3.5 `PVPFrame.lua`: `hk, contribution = GetPVPYesterdayStats()`.
    if ACTIVE == ClientProfile::Wrath {
        return push_pvp_pair(state, |xp| {
            (xp.yesterday_honorable_kills, xp.yesterday_contribution)
        });
    }
    let (kills, dishonorable, contribution) = {
        let sim = borrow_state(state)?;
        let honor = &sim.pvp_honor;
        (
            honor.yesterday_honorable_kills,
            honor.yesterday_dishonorable_kills,
            honor.yesterday_contribution,
        )
    };
    state.push(Val::Num(kills as f64));
    state.push(Val::Num(dishonorable as f64));
    if matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary) {
        state.push(Val::Num(contribution as f64));
        return Ok(3);
    }
    Ok(2)
}

fn get_pvp_this_week_stats(state: &mut LuaState) -> LuaResult<u32> {
    push_pvp_pair(state, |xp| {
        (xp.this_week_honorable_kills, xp.this_week_contribution)
    })
}

fn get_pvp_last_week_stats(state: &mut LuaState) -> LuaResult<u32> {
    let (honorable_kills, dishonorable_kills, contribution, rank) = {
        let state_ref = borrow_state(state)?;
        let xp = &state_ref.pvp_honor;
        (
            xp.last_week_honorable_kills,
            xp.last_week_dishonorable_kills,
            xp.last_week_contribution,
            xp.last_week_rank,
        )
    };
    state.push(Val::Num(honorable_kills as f64));
    state.push(Val::Num(dishonorable_kills as f64));
    state.push(Val::Num(contribution as f64));
    state.push(Val::Num(rank as f64));
    Ok(4)
}

fn get_pvp_session_stats(state: &mut LuaState) -> LuaResult<u32> {
    push_pvp_pair(state, |xp| {
        // INFERRED from the stock 3.3.5 `PVPFrame.lua`: `hk, cp = GetPVPSessionStats()`.
        let second = if ACTIVE == ClientProfile::Wrath {
            xp.session_contribution
        } else {
            xp.session_dishonorable_kills
        };
        (xp.session_honorable_kills, second)
    })
}

fn get_pvp_lifetime_stats(state: &mut LuaState) -> LuaResult<u32> {
    let (honorable_kills, dishonorable_kills, highest_rank) = {
        let state_ref = borrow_state(state)?;
        let xp = &state_ref.pvp_honor;
        (
            xp.lifetime_honorable_kills,
            xp.lifetime_dishonorable_kills,
            xp.lifetime_highest_rank,
        )
    };
    state.push(Val::Num(honorable_kills as f64));
    // INFERRED from the stock 3.3.5 `HonorFrame.lua`: `hk, highestRank = GetPVPLifetimeStats()`.
    if ACTIVE == ClientProfile::Wrath {
        state.push(Val::Num(highest_rank as f64));
        return Ok(2);
    }
    state.push(Val::Num(dishonorable_kills as f64));
    state.push(Val::Num(highest_rank as f64));
    Ok(3)
}

/// `GetPVPRankInfo(rank, faction)`: the client texts `PVP_RANK_<rank>_<faction>`, where rank 5 is the
/// first of the ladder. INFERRED from the texts and the 14 rank badges. UNKNOWN for rank 0.
fn get_pvp_rank_info(state: &mut LuaState) -> LuaResult<u32> {
    let rank = stack_i32(state, 1).unwrap_or(0);
    let faction = match stack_i32(state, 2) {
        Some(faction) => faction,
        None => i32::from(!borrow_state(state)?.player.is_horde()),
    };
    let rank_name = match rank {
        1..=19 if matches!(faction, 0 | 1) => {
            client_string(state, &format!("PVP_RANK_{rank}_{faction}"))?
        }
        _ => create_string(state, "None"),
    };
    state.push(rank_name);
    state.push(Val::Num((rank - 4).max(0).into()));
    Ok(2)
}

/// Wrath has no ladder any more, so every rank is 0 (INFERRED).
fn unit_pvp_rank(state: &mut LuaState) -> LuaResult<u32> {
    let rank = if cfg!(not(feature = "client-wrath")) && stack_arg_is_player(state, 1) {
        borrow_state(state)?.player.honor_level
    } else {
        0
    };
    state.push(Val::Num(rank as f64));
    Ok(1)
}

fn get_pvp_rank_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = borrow_state(state)?.pvp_honor.rank_progress;
    state.push(Val::Num(progress));
    Ok(1)
}

fn push_pvp_pair(
    state: &mut LuaState,
    read: impl FnOnce(&PvpHonorState) -> (i32, i32),
) -> LuaResult<u32> {
    let (first, second) = read(&borrow_state(state)?.pvp_honor);
    state.push(Val::Num(first as f64));
    state.push(Val::Num(second as f64));
    Ok(2)
}

fn stack_arg_is_player(state: &LuaState, index: i32) -> bool {
    val_to_string(state, stack_val(state, index)).as_deref() == Some("player")
}

/// Mists: the vendor panel passes the index of the battleground list.
#[cfg(feature = "client-mists")]
fn world_pvp_area(sim: &SimState, row: usize) -> Option<&WorldPvpBattlegroundInfo> {
    world_area_of_battleground(sim, row)
}
#[cfg(not(feature = "client-mists"))]
fn world_pvp_area(sim: &SimState, row: usize) -> Option<&WorldPvpBattlegroundInfo> {
    sim.world.world_pvp_areas.get(row)
}

pub(super) fn get_world_pvp_area_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let row = index.saturating_sub(1) as usize;
    let Some(area) = world_pvp_area(&*borrow_state(state)?, row).cloned() else {
        return Ok(0);
    };
    let table = create_table(state);
    table_set(state, table, "bgID", Val::Num(area.bg_id as f64));
    table_set(state, table, "canEnter", Val::Bool(area.can_enter));
    table_set(state, table, "canQueue", Val::Bool(area.can_queue));
    table_set(state, table, "isActive", Val::Bool(area.is_active));
    table_set(state, table, "maxLevel", Val::Num(area.max_level as f64));
    table_set(state, table, "minLevel", Val::Num(area.min_level as f64));
    let name = create_string(state, &area.name);
    table_set(state, table, "name", name);
    table_set(state, table, "startTime", Val::Num(area.start_time as f64));
    state.push(table);
    Ok(1)
}

/// `HonorFrameSpecificList_Update` passes the ID of a battleground. INFERRED: the wait is the start
/// time of its outdoor zone; a battleground without a zone has none.
pub(super) fn get_world_pvp_wait_time(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let wait = world_area_of_id(&*borrow_state(state)?, id).map_or(0, |area| area.start_time);
    state.push(Val::Num(f64::from(wait)));
    Ok(1)
}

pub(super) fn get_holiday_bg_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(info) = borrow_state(state)?.world.holiday_bg_info.clone() else {
        return Ok(0);
    };
    push_random_bg_info(state, info)
}

pub(super) fn get_random_bg_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(info) = borrow_state(state)?.world.random_bg_info.clone() else {
        return Ok(0);
    };
    push_random_bg_info(state, info)
}

pub(super) fn get_random_epic_bg_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(info) = borrow_state(state)?.world.random_epic_bg_info.clone() else {
        return Ok(0);
    };
    push_random_bg_info(state, info)
}

fn push_random_bg_info(state: &mut LuaState, info: RandomBGInfo) -> LuaResult<u32> {
    let table = create_table(state);
    table_set(state, table, "bgID", Val::Num(info.bg_id as f64));
    table_set(state, table, "bgIndex", Val::Num(info.bg_index as f64));
    table_set(state, table, "canQueue", Val::Bool(info.can_queue));
    table_set(
        state,
        table,
        "hasRandomWinToday",
        Val::Bool(info.has_random_win_today),
    );
    table_set(state, table, "maxLevel", Val::Num(info.max_level as f64));
    table_set(state, table, "minLevel", Val::Num(info.min_level as f64));
    let name = create_string(state, &info.name);
    table_set(state, table, "name", name);
    state.push(table);
    Ok(1)
}

fn get_num_battleground_types(state: &mut LuaState) -> LuaResult<u32> {
    let row_count = borrow_state(state)?.pvp_catalog.battlegrounds.len();
    state.push(Val::Num(row_count as f64));
    Ok(1)
}

/// `GetBattlegroundInfo` of the clients that do not have `C_PvP.GetBattlegroundInfo`.
/// INFERRED: without an index it reads the battleground that the battlemaster offers.
#[cfg(not(modern_retail_api))]
fn get_battleground_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = match stack_i32(state, 1) {
        Some(index) => usize::try_from(index).ok().and_then(|i| i.checked_sub(1)),
        None => borrow_state(state)?.battlemaster_offer.battleground_row,
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let (record, is_world_area) = {
        let sim = borrow_state(state)?;
        let Some(record) = sim.pvp_catalog.battleground(row, sim.player.level) else {
            return Ok(0);
        };
        let is_world_area = world_area_of_battleground(&sim, row).is_some();
        (record, is_world_area)
    };
    push_battleground_info(state, &record, is_world_area)
}

#[cfg(not(modern_retail_api))]
fn push_battleground_info(
    state: &mut LuaState,
    record: &BattlegroundInfo,
    is_world_area: bool,
) -> LuaResult<u32> {
    let number = |value: Option<u32>| value.map_or(Val::Nil, |v| Val::Num(f64::from(v)));
    let name = create_string(state, &record.name);
    state.push(name);
    state.push(Val::Bool(record.can_enter));
    state.push(Val::Bool(record.is_holiday));
    state.push(Val::Bool(record.is_random));
    state.push(number(record.battleground_id));
    let description = create_string(state, &record.map_description);
    state.push(description);
    state.push(number(record.map_id));
    state.push(Val::Num(f64::from(record.max_players)));
    let game_type = create_string(state, &record.game_type);
    state.push(game_type);
    state.push(number(record.icon.filter(|&icon| icon != 0)));
    let short = create_string(state, &record.short_description);
    state.push(short);
    let long = create_string(state, &record.long_description);
    state.push(long);
    state.push(Val::Num(if is_world_area { 1.0 } else { 0.0 }));
    Ok(13)
}

/// The outdoor PvP zone of a list row (from zero).
#[cfg(not(modern_retail_api))]
fn world_area_of_battleground(sim: &SimState, row: usize) -> Option<&WorldPvpBattlegroundInfo> {
    let id = sim.pvp_catalog.battlegrounds.get(row)?.battleground_id?;
    world_area_of_id(sim, id as i32)
}

fn world_area_of_id(sim: &SimState, id: i32) -> Option<&WorldPvpBattlegroundInfo> {
    let areas = &sim.world.world_pvp_areas;
    areas.iter().find(|area| area.bg_id == id)
}

/// `SortBGList()` applies the order of the native list: minimum level, then ID, with the
/// first rows of Mists. The client table already has that order, so no row moves.
#[cfg(not(vanilla_client_api))]
fn sort_battleground_list(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn request_battleground_instance_info(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub(super) fn get_locklist_map(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let map_id = borrow_state(state)?
        .world
        .locklist_maps
        .get(index.saturating_sub(1) as usize)
        .copied()
        .unwrap_or(0);
    state.push(Val::Num(map_id as f64));
    Ok(1)
}

pub(super) fn get_locklist_map_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let map_id = borrow_state(state)?
        .world
        .locklist_maps
        .get(index.saturating_sub(1) as usize)
        .copied()
        .unwrap_or(0);
    if let Some(name) = locklist_map_name(map_id) {
        let name = create_string(state, name);
        state.push(name);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

pub(super) fn set_locklist_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = stack_i32(state, 1).unwrap_or(0);
    let mut sim = borrow_state_mut(state)?;
    append_locklist_map(&mut sim.world.locklist_maps, map_id);
    Ok(0)
}

fn append_locklist_map(locklist_maps: &mut Vec<u32>, map_id: i32) {
    if map_id <= 0 {
        return;
    }
    let map_id = map_id as u32;
    let mut known_maps = locklist_maps.iter().copied().collect::<HashSet<_>>();
    if known_maps.insert(map_id) {
        locklist_maps.push(map_id);
    }
}

pub(super) fn clear_locklist_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = stack_i32(state, 1).unwrap_or(0) as u32;
    let mut sim = borrow_state_mut(state)?;
    sim.world.locklist_maps.retain(|current| *current != map_id);
    Ok(0)
}

fn locklist_map_name(map_id: u32) -> Option<&'static str> {
    match map_id {
        566 => Some("Eye of the Storm"),
        727 => Some("Silvershard Mines"),
        _ => None,
    }
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_world_pvp_globals(lua)?;
    #[cfg(modern_retail_api)]
    super::real::reward_packs::register(lua.state_mut())?;
    register_battleground_globals(lua)?;
    if ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "GetPVPLifetimeStats", get_pvp_lifetime_stats)?;
        // Retail PlayerScriptDocumentation.lua:597,616; Forever:718,737.
        LuaApiMut::register_function(lua, "GetPVPSessionStats", get_pvp_session_stats)?;
        LuaApiMut::register_function(lua, "GetPVPYesterdayStats", get_pvp_yesterday_stats)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        register_honor_stat_globals(lua)?;
    }
    #[cfg(not(modern_retail_api))]
    register_rank_globals(lua)?;
    Ok(())
}

/// VERIFIED on Mists and Retail (answer 537, part 5): any unit with the aura "Inactive".
fn player_is_pvp_inactive(state: &mut LuaState) -> LuaResult<u32> {
    const INACTIVE_SPELL: i32 = 43681;
    let unit = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| rilua::stdlib::type_error(state, 0, "string"))?;
    let is_inactive = super::auras::unit_has_aura(state, &unit, INACTIVE_SPELL);
    state.push(Val::Bool(is_inactive));
    Ok(1)
}

fn register_world_pvp_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PlayerIsPVPInactive", player_is_pvp_inactive)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::pvp_requests::register(lua)?;
    LuaApiMut::register_function(lua, "IsInActiveWorldPVP", is_in_active_world_pvp)?;
    LuaApiMut::register_function(lua, "GetPVPDesired", get_pvp_desired)?;
    LuaApiMut::register_function(lua, "GetPVPRoles", get_pvp_roles)?;
    LuaApiMut::register_function(lua, "SetPVPRoles", set_pvp_roles)?;
    LuaApiMut::register_function(lua, "ClearBattlemaster", clear_battlemaster)?;
    LuaApiMut::register_function(lua, "GetPersonalRatedInfo", get_personal_rated_info)?;
    Ok(())
}

fn register_honor_stat_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "HonorSystemEnabled", honor_system_enabled)?;
    LuaApiMut::register_function(lua, "GetPVPYesterdayStats", get_pvp_yesterday_stats)?;
    LuaApiMut::register_function(lua, "GetPVPThisWeekStats", get_pvp_this_week_stats)?;
    LuaApiMut::register_function(lua, "GetPVPLastWeekStats", get_pvp_last_week_stats)?;
    LuaApiMut::register_function(lua, "GetPVPSessionStats", get_pvp_session_stats)?;
    LuaApiMut::register_function(lua, "GetPVPLifetimeStats", get_pvp_lifetime_stats)?;
    Ok(())
}

#[cfg(not(modern_retail_api))]
fn register_rank_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetPVPRankInfo", get_pvp_rank_info)?;
    LuaApiMut::register_function(lua, "UnitPVPRank", unit_pvp_rank)?;
    LuaApiMut::register_function(lua, "GetPVPRankProgress", get_pvp_rank_progress)?;
    Ok(())
}

fn register_battleground_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumBattlegroundTypes", get_num_battleground_types)?;
    #[cfg(not(modern_retail_api))]
    LuaApiMut::register_function(lua, "GetBattlegroundInfo", get_battleground_info)?;
    #[cfg(not(vanilla_client_api))]
    LuaApiMut::register_function(lua, "SortBGList", sort_battleground_list)?;
    LuaApiMut::register_function(
        lua,
        "RequestBattlegroundInstanceInfo",
        request_battleground_instance_info,
    )?;
    Ok(())
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn pvp_recent_stats_project_distinct_snapshots() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetPVPLifetimeStats(100, 10, 5)
        A_Admin.SetPVPRecentStats(17, 3, 23, 4)
        local hk, dk = GetPVPSessionStats()
        assert(hk == 17 and dk == 3)
        assert(select('#', GetPVPSessionStats()) == 2)
        local hk, dk = GetPVPYesterdayStats()
        assert(hk == 23 and dk == 4)
        assert(select('#', GetPVPYesterdayStats()) == 2)
        A_Admin.SetPVPRecentStats(31, 2, 9, 1)
        local hk, dk = GetPVPSessionStats()
        assert(hk == 31 and dk == 2)
        local hk, dk = GetPVPYesterdayStats()
        assert(hk == 9 and dk == 1)
        local hk, dk, rank = GetPVPLifetimeStats()
        assert(hk == 100 and dk == 10 and rank == 5)
    "#,
        )
        .unwrap();
}
