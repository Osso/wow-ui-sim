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

use sim_social::lua_api::globals::pvp_probes::clear_battlemaster;
pub(super) use sim_social::lua_api::globals::pvp_probes::clear_locklist_map;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_holiday_bg_info;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_locklist_map;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_locklist_map_name;
use sim_social::lua_api::globals::pvp_probes::get_personal_rated_info;
use sim_social::lua_api::globals::pvp_probes::get_pvp_desired;
use sim_social::lua_api::globals::pvp_probes::get_pvp_lifetime_stats;
use sim_social::lua_api::globals::pvp_probes::get_pvp_roles;
use sim_social::lua_api::globals::pvp_probes::get_pvp_session_stats;
use sim_social::lua_api::globals::pvp_probes::get_pvp_yesterday_stats;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_random_bg_info;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_random_epic_bg_info;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_world_pvp_area_info;
pub(super) use sim_social::lua_api::globals::pvp_probes::get_world_pvp_wait_time;
use sim_social::lua_api::globals::pvp_probes::is_in_active_world_pvp;
use sim_social::lua_api::globals::pvp_probes::player_is_pvp_inactive;
use sim_social::lua_api::globals::pvp_probes::register_battleground_globals;
use sim_social::lua_api::globals::pvp_probes::register_honor_stat_globals;
pub(super) use sim_social::lua_api::globals::pvp_probes::set_locklist_map;
use sim_social::lua_api::globals::pvp_probes::set_pvp_roles;
#[cfg(not(modern_retail_api))]
#[cfg(not(modern_retail_api))]
mod rank_ladder;

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::LuaApiMut;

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
    rank_ladder::register_all(lua)?;
    Ok(())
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
