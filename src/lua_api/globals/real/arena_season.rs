//! `GetCurrentArenaSeason()`: the season number that the host supplies. Zero: no season.
//!
//! Undeclared: Retail and PTR `Mainline/Blizzard_PVPUI.lua:1242`, Forever
//! `Camelot/PVPRankFrame.lua:101`, Mists `Cata/PVPFrame.lua:422`,
//! Wrath `FrameXML/PVPFrame.lua:88`.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Wrath starts in its last season, INFERRED: 3.3.5 ended with season 8.
pub(crate) const INITIAL_SEASON: u32 = if cfg!(feature = "client-wrath") { 8 } else { 0 };

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(not(modern_retail_api))]
    LuaApiMut::register_function(lua, "GetArenaTeam", arena_team)?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "GetCurrentArenaSeasonUsesTeams", season_uses_teams)?;
    #[cfg(any(modern_retail_api, feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "GetPreviousArenaSeason", previous_season)?;
    LuaApiMut::register_function(lua, "GetCurrentArenaSeason", current_season)
}

/// `GetArenaTeam(id)`: Mists, Era and Anniversary have no arena teams, and the player of Wrath is in
/// none.
/// INFERRED: the first value, the team name, is nil then (`Classic/PVPFrameBase.lua:376,603`, Wrath `PVPFrame.lua:115`).
#[cfg(not(modern_retail_api))]
fn arena_team(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

/// `GetCurrentArenaSeasonUsesTeams()`: INFERRED false, for the seasons of these clients have none.
#[cfg(classic_client_api)]
fn season_uses_teams(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCurrentArenaSeason", set_current_season)
}

fn current_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.current_arena_season;
    state.push(Val::Num(f64::from(season)));
    Ok(1)
}

/// INFERRED: the season before the current one. VERIFIED (answer 651f): 0 without a stored season.
#[cfg(any(modern_retail_api, feature = "client-wrath"))]
fn previous_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.current_arena_season;
    state.push(Val::Num(f64::from(season.saturating_sub(1))));
    Ok(1)
}

fn set_current_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.current_arena_season = season;
    Ok(0)
}
