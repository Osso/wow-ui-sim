//! The current Inspect honor reply (R88h145: Forever; Retail inferred).

use std::collections::HashMap;

use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaApiMut, LuaResult, Val, runtime_error, vm::state::LuaState};

#[derive(Default)]
pub(crate) struct InspectHonor {
    pub(crate) selected_guid: Option<String>,
    replies: HashMap<String, HonorReply>,
}

#[derive(Clone, Copy, Default)]
struct HonorReply {
    today_kills: u32,
    lifetime_kills: u32,
    rank: u32,
    progress: u32,
    next_rank: u32,
}

pub(in crate::lua_api) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetInspectHonorData", query)?;
    LuaApiMut::register_function(lua, "ClearInspectPlayer", clear)?;
    #[cfg(feature = "client-retail")]
    LuaApiMut::register_function(lua, "GetInspectArenaData", query_arena)?;
    Ok(())
}

pub(in crate::lua_api) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetInspectHonorData", supply)
}

#[cfg(feature = "client-retail")]
fn query_arena(state: &mut LuaState) -> LuaResult<u32> {
    let bracket = u32::from_stack(state, 1)?;
    let reply = crate::c_api::c_pvp::rating_observations::arena_record(state, bracket)?;
    let values = [
        reply.rating,
        reply.played,
        reply.won,
        reply.weekly_played,
        reply.weekly_won,
    ];
    for value in values {
        state.push(Val::Num(value.into()));
    }
    Ok(values.len() as u32)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let reply = borrow_state(state)?.inspect_honor.current_reply();
    // Only five positions are consumed by Camelot InspectPVPFrame.lua:110.
    let values = [
        reply.today_kills,
        0,
        0,
        0,
        reply.lifetime_kills,
        0,
        reply.rank,
        reply.progress,
        reply.next_rank,
    ];
    for value in values {
        state.push(Val::Num(value.into()));
    }
    Ok(values.len() as u32)
}

impl InspectHonor {
    fn current_reply(&self) -> HonorReply {
        self.selected_guid
            .as_ref()
            .and_then(|guid| self.replies.get(guid))
            .copied()
            .unwrap_or_default()
    }
}

fn clear(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.inspect_honor.selected_guid = None;
    Ok(0)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let guid = existing_guid_for_unit(&*borrow_state(state)?, &unit)
        .ok_or_else(|| runtime_error("SetInspectHonorData: expected an existing unit"))?;
    let Some(today_kills) = Option::<u32>::from_stack(state, 2)? else {
        borrow_state_mut(state)?.inspect_honor.replies.remove(&guid);
        return Ok(0);
    };
    let reply = HonorReply {
        today_kills,
        lifetime_kills: u32::from_stack(state, 3)?,
        rank: u32::from_stack(state, 4)?,
        progress: u32::from_stack(state, 5)?,
        next_rank: u32::from_stack(state, 6)?,
    };
    borrow_state_mut(state)?
        .inspect_honor
        .replies
        .insert(guid, reply);
    Ok(0)
}
