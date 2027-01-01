//! Rated queues, the skirmish requeue and the battlefield manager calls of the modern clients.
//!
//! VERIFIED (clean-room 541, 508-A): each queue needs a selected role; without one it reports the
//! error and sends no request. No function reads an argument or returns a value.
//! INFERRED: a queue has the name of its button in the stock window.

use crate::c_api::global_val;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::battlefield_verbs::{queue_battlefield, queue_rated};
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::{RatedQueue, SimState};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};

/// The bracket of the skirmish button in the stock window.
const ARENA_SKIRMISH: i32 = 4;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let globals: &[(&str, RustFn)] = &[
        ("JoinRatedBattlefield", join_rated_battleground),
        ("JoinArena", join_arena),
        ("JoinRatedSoloShuffle", join_solo_shuffle),
        ("RequeueSkirmish", requeue_skirmish),
        ("BattlefieldMgrQueueInviteResponse", native_stub),
        ("BattlefieldMgrQueueRequest", native_stub),
        ("BattlefieldMgrEntryInviteResponse", native_stub),
        ("BattlefieldMgrExitRequest", native_stub),
    ];
    for &(name, function) in globals {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    let namespace = ensure_namespace(state, "C_PvP")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "JoinRatedBGBlitz",
        join_battleground_blitz,
    )
}

pub(super) fn has_queue_role(state: &mut LuaState) -> LuaResult<bool> {
    let roles = borrow_state(state)?.lfg_roles.clone();
    let selected = roles.tank || roles.healer || roles.dps;
    if !selected {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_LFG_NO_ROLES_SELECTED",
            "ERR_LFG_NO_ROLES_SELECTED",
        )?;
    }
    Ok(selected)
}

fn join_queue(state: &mut LuaState, name_key: &str, rated: RatedQueue) -> LuaResult<u32> {
    let name = global_val(state, name_key);
    let name = val_to_string(state, name).unwrap_or_default();
    queue_rated(state, &name, rated)?;
    Ok(0)
}

fn join_rated_battleground(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    join_queue(state, "PVP_RATED_BATTLEGROUNDS", RatedQueue::Battleground)
}

fn join_battleground_blitz(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    join_queue(state, "PVP_RATED_BG_BLITZ", RatedQueue::Battleground)
}

fn join_solo_shuffle(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    join_queue(state, "PVP_RATED_SOLO_SHUFFLE", RatedQueue::SoloShuffle)
}

/// VERIFIED: only the arena selections 2, 3 and 5 send a request; another one ends silently.
/// INFERRED: the selection is the size of the group, as in the stock window.
fn join_arena(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    let team_size = group_size(&*borrow_state(state)?);
    let name_key = match team_size {
        2 => "ARENA_BATTLES_2V2",
        3 => "ARENA_BATTLES_3V3",
        5 => "ARENA_BATTLES_5V5",
        _ => return Ok(0),
    };
    join_queue(state, name_key, RatedQueue::Arena { team_size })
}

pub(crate) fn group_size(sim: &SimState) -> i32 {
    match sim.party_group_active {
        true => sim.party_members.len() as i32 + 1,
        false => 1,
    }
}

/// VERIFIED: it does not ask for an earlier skirmish.
fn requeue_skirmish(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    if let Some(name) = super::skirmish::queue_name(state, ARENA_SKIRMISH)? {
        queue_battlefield(state, name)?;
    }
    Ok(0)
}

/// VERIFIED: the client itself registers one empty function for the three names.
fn native_stub(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
