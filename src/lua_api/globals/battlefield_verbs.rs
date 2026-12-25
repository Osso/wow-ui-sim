//! PvP / battlefield verbs that mutate `SimState.battlefield_queue` /
//! `battlefield_minimap_visible` and dispatch `UPDATE_BATTLEFIELD_STATUS`.
//!
//! Migrates 6 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `JoinBattlefield(index, joinAs)`    — queue up, status => `Queued`.
//!                                           Fires `UPDATE_BATTLEFIELD_STATUS`.
//! - `AcceptBattlefieldPort(index, yes)` — consume the port dialog.
//!                                           `yes=truthy` → `Active`; else
//!                                           → `None`. Fires the event.
//! - `LeaveBattlefield()`                — clear the queue. Fires the event.
//! - `QueueForLFG(dungeon)`              — alternate queue source with
//!                                           `name = "LFG Dungeon <id>"`.
//!                                           Status => `Queued`. Fires event.
//! - `ToggleBattlefieldMinimap()`        — flip `battlefield_minimap_visible`.
//!                                           Silent (UI-only).
//! - `RequestBattlefieldPositions()`     — refresh signal. Fires
//!                                           `UPDATE_BATTLEFIELD_SCORE`.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::event::Event;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::BattlefieldStatus;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(Event {
        name: name.to_string(),
        args: Vec::new(),
    });
    Ok(())
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_truthy(state: &mut LuaState, index: i32) -> bool {
    match stack_val(state, index) {
        Val::Nil => false,
        Val::Bool(b) => b,
        Val::Num(n) => n != 0.0,
        _ => true,
    }
}

/// `JoinBattlefield(id, joinAs)` — enter the single modeled queue.
/// INFERRED: request IDs outside the visible slot range use slot 1.
pub(super) fn join_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let request_id = stack_i32(state, 1).unwrap_or(1);
    let (slot, name) = {
        let sim = borrow_state(state)?;
        if sim.max_battlefield_id < 1 {
            return Ok(0);
        }
        let slot = if (1..=sim.max_battlefield_id).contains(&request_id) {
            request_id
        } else {
            1
        };
        (slot, queued_battleground_name(&sim, request_id))
    };
    queue_battlefield(state, slot, name)?;
    Ok(0)
}

fn queued_battleground_name(sim: &crate::lua_api::state::SimState, request_id: i32) -> String {
    // Wrath joins instance 0: the first one of the battleground it last requested.
    #[cfg(feature = "client-wrath")]
    if request_id == 0
        && let Some(row) = sim.wrath_legacy.requested_battleground_type.checked_sub(1)
        && let Some(battleground) = sim.pvp_catalog.battlegrounds.get(row)
    {
        return battleground.name.clone();
    }
    sim.world
        .random_bg_info
        .as_ref()
        .filter(|info| info.bg_id == request_id)
        .map(|info| info.name.clone())
        .unwrap_or_else(|| format!("Battleground {request_id}"))
}

/// Places the player in the single modeled battlefield queue slot.
pub(crate) fn queue_battlefield(state: &mut LuaState, index: i32, name: String) -> LuaResult<()> {
    {
        let mut st = borrow_state_mut(state)?;
        st.battlefield_queue = crate::lua_api::state::BattlefieldQueue {
            status: BattlefieldStatus::Queued,
            index,
            name,
            queued_at: Some(st.clock_elapsed()),
            ..Default::default()
        };
    }
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_STATUS", &[])
}

/// `AcceptBattlefieldPort(index, accept)` — accept/decline the port
/// dialog. Truthy `accept` transitions to `Active`; falsy clears to `None`.
fn accept_battlefield_port(state: &mut LuaState) -> LuaResult<u32> {
    let _index = stack_i32(state, 1);
    let accept = stack_truthy(state, 2);
    {
        let mut st = borrow_state_mut(state)?;
        if accept {
            st.battlefield_queue.expiration_deadline = None;
            st.battlefield_queue.assigned_spec = None;
            st.battlefield_queue.queued_at = None;
            st.battlefield_queue.estimated_wait_ms = 0;
            st.battlefield_queue.suspended = false;
            st.battlefield_queue.status = BattlefieldStatus::Active;
        } else {
            st.battlefield_queue = Default::default();
        }
    }
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_STATUS", &[])?;
    Ok(0)
}

/// `LeaveBattlefield()` — drop the queue slot. Fires
/// `UPDATE_BATTLEFIELD_STATUS` so addons observing the drained edge can
/// reset their UI.
fn leave_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut st = borrow_state_mut(state)?;
        st.battlefield_queue = Default::default();
    }
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_STATUS", &[])?;
    Ok(0)
}

/// `QueueForLFG(dungeon)` — populate the queue with an LFG-sourced name.
fn queue_for_lfg(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon = stack_i32(state, 1).unwrap_or(0);
    queue_battlefield(state, 1, format!("LFG Dungeon {dungeon}"))?;
    Ok(0)
}

/// `ToggleBattlefieldMinimap()` — flip `battlefield_minimap_visible`.
/// Silent (UI-only toggle; no event in retail either).
fn toggle_battlefield_minimap(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = borrow_state_mut(state)?;
    st.battlefield_minimap_visible = !st.battlefield_minimap_visible;
    Ok(0)
}

/// `RequestBattlefieldPositions()` — server refresh signal.
fn request_battlefield_positions(state: &mut LuaState) -> LuaResult<u32> {
    push_event(state, "UPDATE_BATTLEFIELD_SCORE")?;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Removed in 11.2.7, before the earliest supported retail epoch.
    // C_PvP.JoinBattlefield retains this queue producer; classic keeps the global.
    #[cfg(not(feature = "retail-12-0-0"))]
    LuaApiMut::register_function(lua, "JoinBattlefield", join_battlefield)?;
    #[cfg(feature = "retail-12-1-5")]
    LuaApiMut::register_function(lua, "JoinSkirmish", crate::c_api::c_pvp::skirmish::join)?;
    #[cfg(feature = "retail-12-1-5")]
    LuaApiMut::register_function(lua, "SurrenderArena", crate::c_api::c_pvp::surrender_arena)?;
    LuaApiMut::register_function(lua, "AcceptBattlefieldPort", accept_battlefield_port)?;
    LuaApiMut::register_function(lua, "LeaveBattlefield", leave_battlefield)?;
    LuaApiMut::register_function(lua, "QueueForLFG", queue_for_lfg)?;
    LuaApiMut::register_function(lua, "ToggleBattlefieldMinimap", toggle_battlefield_minimap)?;
    LuaApiMut::register_function(
        lua,
        "RequestBattlefieldPositions",
        request_battlefield_positions,
    )?;
    Ok(())
}
