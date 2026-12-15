//! Rust pet-battle PvP queue lifecycle for Retail, PTR, and Forever.
//! INFERRED local command boundary; requests are not server acknowledgements.
//! Clean-room (retire-workarounds-92): idle publishes `nil` as the first of
//! 3 values, Start alone changes no state, and only proposal (3) accepts
//! into entry (4). The second/third return units stay UNKNOWN and unmodeled
//! beyond the supplied host inputs below.

use super::pet_battle_runtime_model::PetBattleRequest;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_PetBattles")?;
    register_queue(state, ns)
}

fn register_queue(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetPVPMatchmakingInfo", matchmaking_info)?;
    table_set_rust_fn_static(state, ns, "CanAcceptQueuedPVPMatch", can_accept)?;
    table_set_rust_fn_static(state, ns, "StartPVPMatchmaking", start_matchmaking)?;
    table_set_rust_fn_static(state, ns, "AcceptQueuedPVPMatch", accept_match)
}

fn matchmaking_info(state: &mut LuaState) -> LuaResult<u32> {
    let queue = borrow_state(state)?.pet_battles.runtime.matchmaking.clone();
    // VERIFIED idle arity: three values. PTR idle invents no numbers;
    // PTR queued passes host values unchanged (units UNKNOWN).
    if queue.status == 0
        && crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr
    {
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(3);
    }
    match publish_status(state, queue.status)? {
        Some(status) => state.push(status),
        None => state.push(Val::Nil),
    }
    state.push(Val::Num(f64::from(queue.estimated_time)));
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        state.push(Val::Num(f64::from(queue.queued_time_ms)));
    } else {
        state.push(Val::Num(f64::from(queue.queued_time_ms) * 0.001));
    }
    Ok(3)
}

fn publish_status(state: &mut LuaState, status: u8) -> LuaResult<Option<Val>> {
    let label = match status {
        0 => return Ok(None),
        1 => "queued",
        2 => "suspended",
        3 => "proposal",
        4 => "entry",
        _ => {
            return Err(rilua::runtime_error(
                "unsupported host pet matchmaking state",
            ));
        }
    };
    let value = create_string(state, label);
    Ok(Some(value))
}

fn can_accept(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED supplied eligibility, not a native validation implementation.
    let ready = {
        let sim = borrow_state(state)?;
        let queue = &sim.pet_battles.runtime.matchmaking;
        queue.status == 3 && queue.can_accept
    };
    state.push(Val::Bool(ready));
    Ok(1)
}

fn start_matchmaking(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.pet_battles.is_matchmaking = true;
    sim.pet_battles
        .runtime
        .requests
        .push(PetBattleRequest::StartMatchmaking);
    Ok(0)
}

fn accept_match(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let runtime = &mut sim.pet_battles.runtime;
    // VERIFIED: only proposal state 3 transitions, to entry state 4.
    if runtime.matchmaking.status == 3 {
        runtime.requests.push(PetBattleRequest::AcceptMatch);
        runtime.matchmaking.status = 4;
        runtime.matchmaking.can_accept = false;
    }
    Ok(0)
}
