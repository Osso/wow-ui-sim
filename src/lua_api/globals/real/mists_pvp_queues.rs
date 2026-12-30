//! Rated and world PvP queues of the Mists PvP window (`Blizzard_PVPUI/Mists/Blizzard_PVPUI.lua`).

use std::time::Duration;

use crate::lua_api::globals::battlefield_verbs::queue_rated;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{RatedQueue, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

/// Names of the `BattlemasterList` rows 100 and 6 (5.5.4.70268). INFERRED: the native code
/// takes the name from the queue ID and the status; which name is UNKNOWN (answer 534).
const RATED_BATTLEGROUND: &str = "Rated Battleground";
const ALL_ARENAS: &str = "All Arenas";

#[derive(Default)]
pub(crate) struct WorldPvpQueues {
    /// Battlefield of the last `BATTLEFIELD_AUTO_QUEUE` offer.
    auto_offer: Option<i32>,
    /// Battlefield of the last `WORLD_PVP_QUEUE` offer.
    offer: Option<i32>,
    joined: Option<JoinedQueue>,
}

impl WorldPvpQueues {
    fn offered(&self, is_auto: bool) -> Option<i32> {
        if is_auto { self.auto_offer } else { self.offer }
    }
}

struct JoinedQueue {
    battlefield: i32,
    since: Duration,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "JoinRatedBattlefield", join_rated_battleground)?;
    LuaApiMut::register_function(lua, "JoinArena", join_arena)?;
    LuaApiMut::register_function(lua, "JoinWorldPVPQueue", join_world_queue)?;
    LuaApiMut::register_function(lua, "GetWorldPVPQueueMapName", offered_map_name)?;
    LuaApiMut::register_function(lua, "GetWorldPVPQueueStatus", world_queue_status)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("OfferWorldPVPQueue", offer_world_queue)
}

fn join_rated_battleground(state: &mut LuaState) -> LuaResult<u32> {
    queue_rated(state, RATED_BATTLEGROUND, RatedQueue::Battleground)?;
    Ok(0)
}

fn join_arena(state: &mut LuaState) -> LuaResult<u32> {
    let team_size = {
        let sim = borrow_state(state)?;
        match sim.party_group_active {
            true => sim.party_members.len() as i32 + 1,
            false => 1,
        }
    };
    queue_rated(state, ALL_ARENAS, RatedQueue::Arena { team_size })?;
    Ok(0)
}

/// `JoinWorldPVPQueue(isAuto, asGroup, battlefieldID)`: the window names the battlefield, the
/// popups accept the offer. UNKNOWN: the native event of a joined queue; none is sent.
fn join_world_queue(state: &mut LuaState) -> LuaResult<u32> {
    let is_auto = bool::from_stack(state, 1)?;
    let battlefield = Option::<i32>::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let battlefield = battlefield.or_else(|| sim.world_pvp_queues.offered(is_auto));
    if let Some(battlefield) = battlefield {
        let since = sim.clock_elapsed();
        sim.world_pvp_queues.joined = Some(JoinedQueue { battlefield, since });
    }
    Ok(0)
}

fn battlefield_name(sim: &SimState, battlefield: i32) -> String {
    let areas = &sim.world.world_pvp_areas;
    areas
        .iter()
        .find(|area| area.bg_id == battlefield)
        .map(|area| area.name.clone())
        .unwrap_or_default()
}

/// `GetWorldPVPQueueMapName(isAuto)`: the battlefield of the offer; empty without one.
fn offered_map_name(state: &mut LuaState) -> LuaResult<u32> {
    let is_auto = bool::from_stack(state, 1)?;
    let name = {
        let sim = borrow_state(state)?;
        let offered = sim.world_pvp_queues.offered(is_auto);
        offered.map(|battlefield| battlefield_name(&sim, battlefield))
    };
    let name = create_string(state, &name.unwrap_or_default());
    state.push(name);
    Ok(1)
}

/// status, map name, battlefield ID, time to enter, average wait, start of the wait, suspended.
/// The model has one world queue, in slot 1.
fn world_queue_status(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let (status, name, battlefield, since) = {
        let sim = borrow_state(state)?;
        match &sim.world_pvp_queues.joined {
            Some(queue) if slot == 1 => (
                "queued",
                battlefield_name(&sim, queue.battlefield),
                queue.battlefield,
                queue.since,
            ),
            _ => ("none", String::new(), 0, Duration::ZERO),
        }
    };
    let status = create_string(state, status);
    let name = create_string(state, &name);
    state.push(status);
    state.push(name);
    state.push(Val::Num(battlefield.into()));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(since.as_secs_f64()));
    state.push(Val::Bool(false));
    Ok(7)
}

/// `A_Admin.OfferWorldPVPQueue(battlefieldID, isAuto)`: the server offers a battlefield.
fn offer_world_queue(state: &mut LuaState) -> LuaResult<u32> {
    let battlefield = i32::from_stack(state, 1)?;
    let is_auto = bool::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if battlefield_name(&sim, battlefield).is_empty() {
            return Err(runtime_error(
                "A_Admin.OfferWorldPVPQueue: unknown battlefield",
            ));
        }
        let queues = &mut sim.world_pvp_queues;
        let offer = match is_auto {
            true => &mut queues.auto_offer,
            false => &mut queues.offer,
        };
        *offer = Some(battlefield);
    }
    let event = if is_auto {
        "BATTLEFIELD_AUTO_QUEUE"
    } else {
        "WORLD_PVP_QUEUE"
    };
    dispatch_event_now(state, event, &[])?;
    Ok(0)
}
