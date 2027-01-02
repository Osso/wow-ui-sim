//! PvP / battlefield verbs that mutate `SimState.battlefield_queue` and dispatch
//! `UPDATE_BATTLEFIELD_STATUS`.
//!
//! Migrates 6 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `JoinBattlefield(index, joinAs)`    — (global: Wrath only) queue up, status => `Queued`.
//!                                           Fires `UPDATE_BATTLEFIELD_STATUS`.
//! - `AcceptBattlefieldPort(index, yes)` — consume the port dialog.
//!                                           `yes=truthy` → `Active`; else
//!                                           → `None`. Fires the event.
//! - `LeaveBattlefield()`                — clear the queue. Fires the event.
//! - `QueueForLFG(dungeon)`              — alternate queue source with
//!                                           `name = "LFG Dungeon <id>"`.
//!                                           Status => `Queued`. Fires event.
//! - `RequestBattlefieldPositions()`     — (Wrath only) position request without an event.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(any(feature = "client-mists", modern_retail_api))]
use crate::lua_api::state::RatedQueue;
use crate::lua_api::state::{BattlefieldQueue, BattlefieldStatus, SimState};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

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

/// A new queue takes the lowest free slot ID: VERIFIED for Retail (answer 250), INFERRED for
/// the other clients. The model has one slot.
const LOWEST_FREE_SLOT: i32 = 1;

/// `JoinBattlefield` enters the single modeled queue.
/// Classic: `(id, joinAsGroup, instanceIndex)`; Wrath: `(line, joinAsGroup)` of the
/// battleground that the battlemaster offers.
/// INFERRED: `instanceIndex` is a line of the battlemaster window; line 1 is "First Available".
/// Wrath counts the lines from zero.
pub fn join_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let request_id = stack_i32(state, 1).unwrap_or(1);
    let line = if cfg!(feature = "client-wrath") {
        Some(request_id)
    } else {
        stack_i32(state, 3).map(|index| index.saturating_sub(1))
    };
    let line = line
        .and_then(|line| usize::try_from(line).ok())
        .unwrap_or(0);
    let queue = {
        let sim = borrow_state(state)?;
        BattlefieldQueue {
            index: LOWEST_FREE_SLOT,
            name: queued_battleground_name(&sim, request_id),
            instance_id: sim.battlemaster_offer.instance_on_line(line),
            ..Default::default()
        }
    };
    enter_queue(state, queue)?;
    Ok(0)
}

/// Name of the battleground that the battlemaster offers. A Wrath request gives a line of its
/// window, or of the arena window (`ArenaFrame.lua:118`); the other clients give the ID of the
/// battleground.
fn offered_battleground_name(sim: &SimState, request_id: i32) -> Option<String> {
    if cfg!(feature = "client-wrath") && sim.world.battlefield_arena {
        return None;
    }
    let row = sim.battlemaster_offer.battleground_row?;
    let battleground = sim.pvp_catalog.battlegrounds.get(row)?;
    let id = i32::try_from(battleground.battleground_id?).ok()?;
    (cfg!(feature = "client-wrath") || id == request_id).then(|| battleground.name.clone())
}

fn queued_battleground_name(sim: &SimState, request_id: i32) -> String {
    if let Some(name) = offered_battleground_name(sim, request_id) {
        return name;
    }
    sim.world
        .random_bg_info
        .as_ref()
        .filter(|info| info.bg_id == request_id)
        .map(|info| info.name.clone())
        .unwrap_or_else(|| format!("Battleground {request_id}"))
}

/// Places the player in the single modeled battlefield queue slot.
pub(crate) fn queue_battlefield(state: &mut LuaState, name: String) -> LuaResult<()> {
    let queue = BattlefieldQueue {
        index: LOWEST_FREE_SLOT,
        name,
        ..Default::default()
    };
    enter_queue(state, queue)
}

/// Places the group in the queue for a rated match.
#[cfg(any(feature = "client-mists", modern_retail_api))]
pub(crate) fn queue_rated(state: &mut LuaState, name: &str, rated: RatedQueue) -> LuaResult<()> {
    let queue = BattlefieldQueue {
        index: LOWEST_FREE_SLOT,
        name: name.into(),
        rated: Some(rated),
        ..Default::default()
    };
    enter_queue(state, queue)
}

/// Starts the wait of `queue` and reports it.
fn enter_queue(state: &mut LuaState, queue: BattlefieldQueue) -> LuaResult<()> {
    let index = queue.index;
    {
        let mut st = borrow_state_mut(state)?;
        let queued_at = Some(st.clock_elapsed());
        st.supply_battlefield_queue(BattlefieldQueue {
            status: BattlefieldStatus::Queued,
            queued_at,
            ..queue
        });
    }
    report_status(state, index)
}

/// VERIFIED (PvpInfoDocumentation.lua): the payload is `battleFieldIndex`, never nil.
fn report_status(state: &mut LuaState, index: i32) -> LuaResult<()> {
    let index = Val::Num(f64::from(index));
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_STATUS", &[index])
}

/// `AcceptBattlefieldPort(index, accept)` — accept/decline the port
/// dialog. Truthy `accept` transitions to `Active`; falsy clears to `None`.
/// Answer 255, VERIFIED for Retail and Mists, INFERRED for the others: false for a slot without
/// a queue, or to enter after the time for it ended; else true, in every state of the queue.
/// The native slot changes with the answer of the server; the simulator changes it here.
fn accept_battlefield_port(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 1)
        .ok_or_else(|| plain_usage_error(state, "Usage: AcceptBattlefieldPort(id, accept)"))?;
    let accept = stack_truthy(state, 2);
    let answered = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed();
        let is_too_late = accept && sim.battlefield_queue.port_has_expired(now);
        !is_too_late && answer_port_offer(&mut sim.battlefield_queue, slot, accept)
    };
    if answered {
        report_status(state, slot)?;
    }
    state.push(Val::Bool(answered));
    Ok(1)
}

/// Returns false when `slot` has no queue.
fn answer_port_offer(queue: &mut BattlefieldQueue, slot: i32, accept: bool) -> bool {
    if queue.status == BattlefieldStatus::None || queue.index != slot {
        return false;
    }
    if accept {
        queue.expiration_deadline = None;
        queue.assigned_spec = None;
        queue.queued_at = None;
        queue.estimated_wait_ms = 0;
        queue.suspended = false;
        queue.status = BattlefieldStatus::Active;
    } else {
        *queue = Default::default();
    }
    true
}

/// `LeaveBattlefield()` — drop the queue slot. Fires
/// `UPDATE_BATTLEFIELD_STATUS` so addons observing the drained edge can
/// reset their UI.
fn leave_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let mut sim = borrow_state_mut(state)?;
        sim.scoreboard.leave_match();
        std::mem::take(&mut sim.battlefield_queue).index
    };
    report_status(state, index)?;
    Ok(0)
}

/// `QueueForLFG(dungeon)` — populate the queue with an LFG-sourced name.
fn queue_for_lfg(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon = stack_i32(state, 1).unwrap_or(0);
    queue_battlefield(state, format!("LFG Dungeon {dungeon}"))?;
    Ok(0)
}

/// `RequestBattlefieldPositions()`: `UIParent` and the world map ask on every frame and then read
/// the positions. No event answers it (INFERRED); scores have `RequestBattlefieldScoreData`.
fn request_battlefield_positions(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(lua, "JoinSkirmish", crate::c_api::c_pvp::skirmish::join)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(lua, "SurrenderArena", crate::c_api::c_pvp::surrender_arena)?;
    LuaApiMut::register_function(lua, "AcceptBattlefieldPort", accept_battlefield_port)?;
    LuaApiMut::register_function(lua, "LeaveBattlefield", leave_battlefield)?;
    LuaApiMut::register_function(lua, "QueueForLFG", queue_for_lfg)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Wrath
    ) {
        // `BattlefieldFrame.lua` and `WorldMapFrame.lua` call these. The later clients
        // have neither; there `C_PvP.JoinBattlefield` joins the queue.
        LuaApiMut::register_function(lua, "JoinBattlefield", join_battlefield)?;
        LuaApiMut::register_function(
            lua,
            "RequestBattlefieldPositions",
            request_battlefield_positions,
        )?;
    }
    Ok(())
}
