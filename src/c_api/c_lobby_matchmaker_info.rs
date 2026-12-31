//! Host-supplied mainline lobby-entry capability, independent of event realm queues.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::LobbyQueue;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_LobbyMatchmakerInfo")?;
    table_set_rust_fn_static(state, ns, "IsInQueue", in_queue)?;
    // Mists, Era and Anniversary have only this query (API lists of the clients).
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    for (name, function) in [
        ("GetCurrQueuePlaylistEntry", playlist as rilua::RustFn),
        ("GetCurrQueueState", queue_state),
        ("GetQueueStartTime", start_time),
        ("EnterQueue", enter_queue),
        ("AbandonQueue", abandon),
        ("RespondToQueuePop", respond),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    table_set_rust_fn_static(
        state,
        ns,
        "GetQueueFromMainlineEnabled",
        mainline_queue_enabled,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function(
            "SetMainlineLobbyQueueEnabled",
            supply_mainline_queue_enabled,
        )?
        .set_function("SetMainlineLobbyQueued", supply_in_queue)?
        .set_function("SetMainlineLobbyQueueDetails", supply_details)?
        .set_function("GetMainlineLobbyQueueResponse", read_response)
}

fn mainline_queue_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.game_rules.mainline_lobby_queue_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn supply_mainline_queue_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .game_rules
        .mainline_lobby_queue_enabled = enabled;
    Ok(0)
}

fn in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = borrow_state(state)?.game_rules.mainline_lobby().is_active();
    state.push(Val::Bool(queued));
    Ok(1)
}

fn supply_in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .game_rules
        .mainline_lobby_mut()
        .set_queued(queued);
    Ok(0)
}

// INFERRED: the host supplies the server queue snapshot, including its clock origin.
fn supply_details(state: &mut LuaState) -> LuaResult<u32> {
    let playlist = i32::from_stack(state, 1)?;
    let status = i32::from_stack(state, 2)?;
    let start_time = f64::from_stack(state, 3)?;
    let active = bool::from_stack(state, 4)?;
    let queue = LobbyQueue::from_snapshot(playlist, status, start_time, active)
        .ok_or_else(|| rilua::runtime_error("invalid lobby queue snapshot"))?;
    *borrow_state_mut(state)?.game_rules.mainline_lobby_mut() = queue;
    Ok(0)
}

fn playlist(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby().playlist();
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn queue_state(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby().status();
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn start_time(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .game_rules
        .mainline_lobby()
        .start_time();
    state.push(Val::Num(value));
    Ok(1)
}

// VERIFIED (r88h310 answer:9-10): all eight members are registered
// in both builds; Forever `EnterQueue` reads `playlistEntry` and
// calls the queue-entry helper opaque `unknown_1423066f0` (FG:529).
// The observable enter effect stays UNKNOWN (answer:62,69): no queue
// state write is retained. Simulator registration only: read the
// entry and return no values, without recording queue membership
// (`IsInQueue` membership stays host-supplied via `A_Admin`).
fn enter_queue(state: &mut LuaState) -> LuaResult<u32> {
    let _playlist_entry = i32::from_stack(state, 1)?;
    Ok(0)
}

// VERIFIED (R88h188, Retail 70688): local clear retains playlist and start time.
fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.game_rules.mainline_lobby_queue_enabled;
    if enabled {
        borrow_state_mut(state)?
            .game_rules
            .mainline_lobby_mut()
            .abandon();
        dispatch_abandoned(state)?;
    }
    Ok(0)
}

fn dispatch_abandoned(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_api::globals::lfg_list::fire_event_with_args(
        state,
        "LOBBY_MATCHMAKER_QUEUE_ABANDONED",
        vec![],
    )
}

// VERIFIED (R88h188): decline clears and emits the local event before submission.
// INFERRED: retain the outbound response as a host observation, not server settlement.
fn respond(state: &mut LuaState) -> LuaResult<u32> {
    let accept = bool::from_stack(state, 1)?;
    let proposed = borrow_state(state)?
        .game_rules
        .mainline_lobby()
        .is_proposed();
    if !proposed {
        return Ok(0);
    }
    if !accept {
        borrow_state_mut(state)?
            .game_rules
            .mainline_lobby_mut()
            .decline();
        dispatch_abandoned(state)?;
    }
    borrow_state_mut(state)?
        .game_rules
        .mainline_lobby_mut()
        .record_response(accept);
    Ok(0)
}

fn read_response(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby().response();
    state.push(value.map_or(Val::Nil, Val::Bool));
    Ok(1)
}
