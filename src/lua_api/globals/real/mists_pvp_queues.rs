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

const WORLD_SLOTS: std::ops::RangeInclusive<i32> = 1..=2;
/// The model has one joined world queue.
const JOINED_SLOT: i32 = 1;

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

/// `JoinWorldPVPQueue(isAuto, asGroup, battlefieldID)`: ID 0 or none accepts the last offer.
/// Simulator policy, as for a battleground: the server accepts at once. VERIFIED (answer 535):
/// the native call fires no event itself; INFERRED: the server update fires this one.
fn join_world_queue(state: &mut LuaState) -> LuaResult<u32> {
    let is_auto = bool::from_stack(state, 1)?;
    let requested = Option::<i32>::from_stack(state, 3)?.filter(|&id| id != 0);
    {
        let mut sim = borrow_state_mut(state)?;
        let offered = sim.world_pvp_queues.offered(is_auto);
        let Some(battlefield) = requested.or(offered) else {
            return Ok(0);
        };
        let since = sim.clock_elapsed();
        sim.world_pvp_queues.joined = Some(JoinedQueue { battlefield, since });
    }
    let slot = Val::Num(JOINED_SLOT.into());
    dispatch_event_now(state, "UPDATE_BATTLEFIELD_STATUS", &[slot])?;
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

/// Answer 535: status, area name, ID, seconds left to enter, a number of unknown meaning,
/// milliseconds since the stored tick, a boolean of unknown meaning. An empty slot has tick 0.
/// The model never reaches the state "confirm", so the time left is 0.
fn world_queue_status(state: &mut LuaState) -> LuaResult<u32> {
    let slot = Option::<i32>::from_stack(state, 1)?
        .ok_or_else(|| runtime_error("Usage: GetWorldPVPQueueStatus(index)"))?;
    if !WORLD_SLOTS.contains(&slot) {
        return Ok(0);
    }
    let (joined, now) = {
        let sim = borrow_state(state)?;
        let joined = sim.world_pvp_queues.joined.as_ref();
        let joined = joined.filter(|_| slot == JOINED_SLOT).map(|queue| {
            let name = battlefield_name(&sim, queue.battlefield);
            (name, queue.battlefield, queue.since)
        });
        (joined, sim.clock_elapsed())
    };
    let (status, name, battlefield, since) = match joined {
        Some((name, battlefield, since)) => {
            let name = create_string(state, &name);
            ("queued", name, battlefield, since)
        }
        None => ("none", Val::Nil, 0, Duration::ZERO),
    };
    let status = create_string(state, status);
    state.push(status);
    state.push(name);
    state.push(Val::Num(battlefield.into()));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(now.saturating_sub(since).as_millis() as f64));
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
