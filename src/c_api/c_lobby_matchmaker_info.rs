//! Host-supplied mainline lobby-entry capability, independent of event realm queues.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// PlunderstormQueueState, LobbyMatchmakerInfoDocumentation.lua:125-128.
const NONE: i32 = 0;
const QUEUED: i32 = 1;
const PROPOSED: i32 = 2;
const SUSPENDED: i32 = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct LobbyQueue {
    playlist: i32,
    status: i32,
    start_time: f64,
    response: Option<bool>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_LobbyMatchmakerInfo")?;
    table_set_rust_fn_static(state, ns, "IsInQueue", in_queue)?;
    for (name, function) in [
        ("GetCurrQueuePlaylistEntry", playlist as rilua::RustFn),
        ("GetCurrQueueState", queue_state),
        ("GetQueueStartTime", start_time),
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
    let queued = borrow_state(state)?.game_rules.mainline_lobby_queued;
    state.push(Val::Bool(queued));
    Ok(1)
}

fn supply_in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.game_rules.mainline_lobby_queued = queued;
    sim.game_rules.mainline_lobby.status = if queued { QUEUED } else { NONE };
    Ok(0)
}

// INFERRED: the host supplies the server queue snapshot, including its clock origin.
fn supply_details(state: &mut LuaState) -> LuaResult<u32> {
    let playlist = i32::from_stack(state, 1)?;
    let status = i32::from_stack(state, 2)?;
    let start_time = f64::from_stack(state, 3)?;
    if !(NONE..=SUSPENDED).contains(&status) || !start_time.is_finite() || start_time < 0.0 {
        return Err(rilua::runtime_error("invalid lobby queue snapshot"));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.game_rules.mainline_lobby_queued = status != NONE;
    sim.game_rules.mainline_lobby = LobbyQueue {
        playlist,
        status,
        start_time,
        response: None,
    };
    Ok(0)
}

fn playlist(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby.playlist;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn queue_state(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby.status;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn start_time(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby.start_time;
    state.push(Val::Num(value));
    Ok(1)
}

fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let was_queued = {
        let mut sim = borrow_state_mut(state)?;
        let queued = sim.game_rules.mainline_lobby_queued;
        sim.game_rules.mainline_lobby_queued = false;
        sim.game_rules.mainline_lobby = LobbyQueue::default();
        queued
    };
    if was_queued {
        crate::lua_api::globals::lfg_list::fire_event_with_args(
            state,
            "LOBBY_MATCHMAKER_QUEUE_ABANDONED",
            vec![],
        )?;
    }
    Ok(0)
}

// INFERRED: a response records the pending choice; server settlement is supplied separately.
fn respond(state: &mut LuaState) -> LuaResult<u32> {
    let accept = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let queue = &mut sim.game_rules.mainline_lobby;
    if queue.status == PROPOSED {
        queue.response = Some(accept);
    }
    Ok(0)
}

fn read_response(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby.response;
    state.push(value.map_or(Val::Nil, Val::Bool));
    Ok(1)
}
