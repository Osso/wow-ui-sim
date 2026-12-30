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
    LuaApiMut::register_function(lua, "GetCurrentArenaSeason", current_season)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCurrentArenaSeason", set_current_season)
}

fn current_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.current_arena_season;
    state.push(Val::Num(f64::from(season)));
    Ok(1)
}

fn set_current_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.current_arena_season = season;
    Ok(0)
}
