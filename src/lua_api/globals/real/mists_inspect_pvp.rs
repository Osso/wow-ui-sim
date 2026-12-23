//! Mists inspect PvP tab: honor request and arena ratings
//! (`Blizzard_InspectUI/Mists/InspectPVPFrame.lua`).

use crate::c_api::c_pvp::rating_observations::arena_record;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// 2v2, 3v3 and 5v5 are brackets 1 to 3 of the rating records.
const ARENA_BRACKETS: std::ops::RangeInclusive<i32> = 1..=3;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "HasInspectHonorData", has_data)?;
    LuaApiMut::register_function(lua, "RequestInspectHonorData", request)?;
    LuaApiMut::register_function(lua, "GetInspectArenaData", arena)?;
    Ok(())
}

fn has_data(state: &mut LuaState) -> LuaResult<u32> {
    let replied = {
        let sim = borrow_state(state)?;
        let ratings = &sim.pvp_ratings;
        ratings.selected_guid.is_some() && ratings.selected_guid == ratings.replied_guid
    };
    state.push(Val::Bool(replied));
    Ok(1)
}

/// The reply arrives after the call returns.
fn request(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.pvp_ratings.selected_guid.is_some() {
        defer_rust_event(state, deliver_reply, "INSPECT_HONOR_UPDATE")?;
    }
    Ok(0)
}

fn deliver_reply(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.pvp_ratings.replied_guid = sim.pvp_ratings.selected_guid.clone();
    }
    dispatch_event_now(state, "INSPECT_HONOR_UPDATE", &[])?;
    Ok(0)
}

/// rating, season played, season won, weekly played, weekly won.
fn arena(state: &mut LuaState) -> LuaResult<u32> {
    let team = i32::from_stack(state, 1)?;
    if !ARENA_BRACKETS.contains(&team) {
        return Ok(0);
    }
    let record = arena_record(state, team as u32)?;
    let values = [
        record.rating,
        record.played,
        record.won,
        record.weekly_played,
        record.weekly_won,
    ];
    for value in values {
        state.push(Val::Num(value.into()));
    }
    Ok(values.len() as u32)
}
