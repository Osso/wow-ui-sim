//! Supplied world-state values for outdoor PvP timers.
use std::time::{SystemTime, UNIX_EPOCH};

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

pub use crate::lua_api::state_types::data::pvp_fields::OutdoorPvpWorldState;

/// UI map of the zone.
pub(crate) const WINTERGRASP: i32 = 123;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetOutdoorPvPWaitTime", query)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local pvpWaitTime = C_PvP.GetOutdoorPvPWaitTime(uiMapID)";
    let map_id = read_map_id(state, USAGE)?;
    push_wait(state, map_id)
}

fn push_wait(state: &mut LuaState, map_id: i32) -> LuaResult<u32> {
    let deadline = read_deadline(state, wait_keys(map_id))?;
    let now = unix_seconds().map_err(runtime_error)?;
    let remaining = deadline.map(|deadline| i128::from(deadline) - i128::from(now));
    let result = match remaining {
        Some(seconds) if seconds > 0 => Val::Num(seconds as f64),
        _ => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

/// The Wrath form of the same timer: nothing while the battle is in progress.
#[cfg(feature = "client-wrath")]
pub(crate) fn get_wintergrasp_wait_time(state: &mut LuaState) -> LuaResult<u32> {
    push_wait(state, WINTERGRASP)
}

/// INFERRED: the queue opens 15 minutes before the battle and stays open while it goes on.
#[cfg(feature = "client-wrath")]
pub(crate) fn can_queue_for_wintergrasp(state: &mut LuaState) -> LuaResult<u32> {
    const QUEUE_SECONDS: i64 = 15 * 60;
    let now = unix_seconds().map_err(runtime_error)?;
    let open = read_deadline(state, wait_keys(WINTERGRASP))?
        .is_none_or(|deadline| deadline - now <= QUEUE_SECONDS);
    state.push(if open { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}

/// `A_Admin.SetOutdoorPvPWait(uiMapID, seconds)`: without seconds the battle is in progress.
pub(super) fn supply_wait(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let seconds = Option::<u32>::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .outdoor_pvp_world_state
        .set_wait(map_id, seconds)
        .map_err(runtime_error)?;
    Ok(0)
}

impl OutdoorPvpWorldState {
    pub(crate) fn set_wait(&mut self, map_id: i32, seconds: Option<u32>) -> Result<(), String> {
        let (gate, deadline) =
            wait_keys(map_id).ok_or_else(|| format!("map {map_id} has no outdoor battle"))?;
        self.values.insert(gate, i64::from(seconds.is_some()));
        if let Some(seconds) = seconds {
            let now = unix_seconds()?;
            self.values.insert(deadline, now + i64::from(seconds));
        }
        Ok(())
    }
}

fn read_map_id(state: &mut LuaState, usage: &str) -> LuaResult<i32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(text) => state
            .gc
            .string_arena
            .get(text)
            .and_then(|s| std::str::from_utf8(s.data()).ok())
            .and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
    .ok_or_else(|| runtime_error(usage.to_owned()))?;
    if !number.is_finite() || number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(runtime_error(usage.to_owned()));
    }
    Ok(number.trunc() as i32)
}

fn wait_keys(map_id: i32) -> Option<(i32, i32)> {
    match map_id {
        WINTERGRASP => Some((3801, 4354)),
        244 => Some((5387, 5332)),
        _ => None,
    }
}

fn read_deadline(state: &mut LuaState, keys: Option<(i32, i32)>) -> LuaResult<Option<i64>> {
    let sim = borrow_state(state)?;
    Ok(keys.and_then(|(gate, deadline)| {
        let values = &sim.outdoor_pvp_world_state.values;
        values
            .get(&gate)
            .filter(|value| **value != 0)
            .map(|_| *values.get(&deadline).unwrap_or(&0))
    }))
}

fn unix_seconds() -> Result<i64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .map_err(|error| format!("system clock precedes Unix epoch: {error}"))
}
