//! Honor request of the inspect window on Mists, Era and Anniversary
//! (`Blizzard_InspectUI/{Mists/InspectPVPFrame,Vanilla/InspectHonorFrame}.lua`).

use std::collections::HashMap;

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Default)]
pub(crate) struct ClassicInspect {
    /// Player of the last accepted `NotifyInspect`.
    pub(crate) selected_guid: Option<String>,
    replied_guid: Option<String>,
    honor: HashMap<String, InspectedHonor>,
}

#[derive(Clone, Copy, Default)]
struct InspectedHonor {
    /// In the order of the results of `GetInspectHonorData`.
    values: [u32; 12],
    rank_progress: f64,
}

impl ClassicInspect {
    fn has_reply(&self) -> bool {
        self.selected_guid.is_some() && self.selected_guid == self.replied_guid
    }

    fn replied_honor(&self) -> InspectedHonor {
        self.selected_guid
            .as_ref()
            .filter(|_| self.has_reply())
            .and_then(|guid| self.honor.get(guid))
            .copied()
            .unwrap_or_default()
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "HasInspectHonorData", has_data)?;
    LuaApiMut::register_function(lua, "RequestInspectHonorData", request)?;
    LuaApiMut::register_function(lua, "GetInspectHonorData", honor_data)?;
    LuaApiMut::register_function(lua, "GetInspectPVPRankProgress", rank_progress)?;
    #[cfg(feature = "client-mists")]
    LuaApiMut::register_function(lua, "GetInspectArenaData", arena)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetInspectHonorData", supply_honor)
}

fn has_data(state: &mut LuaState) -> LuaResult<u32> {
    let replied = borrow_state(state)?.classic_inspect.has_reply();
    state.push(Val::Bool(replied));
    Ok(1)
}

/// The reply arrives after the call returns.
fn request(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.classic_inspect.selected_guid.is_some() {
        defer_rust_event(state, deliver_reply, "INSPECT_HONOR_UPDATE")?;
    }
    Ok(0)
}

fn deliver_reply(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.classic_inspect.replied_guid = sim.classic_inspect.selected_guid.clone();
    }
    dispatch_event_now(state, "INSPECT_HONOR_UPDATE", &[])?;
    Ok(0)
}

/// VERIFIED order (`Vanilla/InspectHonorFrame.lua:20`): kills and dishonorable kills of the session,
/// kills and honor of yesterday, of this week and of last week, standing of last week, then
/// kills, dishonorable kills and highest rank of the lifetime.
fn honor_data(state: &mut LuaState) -> LuaResult<u32> {
    let values = borrow_state(state)?.classic_inspect.replied_honor().values;
    for value in values {
        state.push(Val::Num(value.into()));
    }
    Ok(values.len() as u32)
}

/// INFERRED range 0 to 1, as `GetPVPRankProgress`.
fn rank_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = borrow_state(state)?
        .classic_inspect
        .replied_honor()
        .rank_progress;
    state.push(Val::Num(progress));
    Ok(1)
}

/// `A_Admin.SetInspectHonorData(unit, <the 12 results of GetInspectHonorData>, rankProgress)`
fn supply_honor(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let guid = existing_guid_for_unit(&*borrow_state(state)?, &unit)
        .ok_or_else(|| runtime_error("SetInspectHonorData: expected an existing unit"))?;
    let mut honor = InspectedHonor::default();
    for (index, value) in (2..).zip(honor.values.iter_mut()) {
        *value = u32::from_stack(state, index)?;
    }
    honor.rank_progress = f64::from_stack(state, 14)?;
    borrow_state_mut(state)?
        .classic_inspect
        .honor
        .insert(guid, honor);
    Ok(0)
}

/// 2v2, 3v3 and 5v5 are brackets 1 to 3: rating, season played, season won, weekly played, weekly won.
#[cfg(feature = "client-mists")]
fn arena(state: &mut LuaState) -> LuaResult<u32> {
    let team = i32::from_stack(state, 1)?;
    if !(1..=3).contains(&team) {
        return Ok(0);
    }
    let record = crate::c_api::c_pvp::rating_observations::arena_record(state, team as u32)?;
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
