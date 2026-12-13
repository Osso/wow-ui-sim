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
    active: bool,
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
    let queued = borrow_state(state)?.game_rules.mainline_lobby.active;
    state.push(Val::Bool(queued));
    Ok(1)
}

fn supply_in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.game_rules.mainline_lobby.active = queued;
    sim.game_rules.mainline_lobby.status = if queued { QUEUED } else { NONE };
    Ok(0)
}

// INFERRED: the host supplies the server queue snapshot, including its clock origin.
fn supply_details(state: &mut LuaState) -> LuaResult<u32> {
    let playlist = i32::from_stack(state, 1)?;
    let status = i32::from_stack(state, 2)?;
    let start_time = f64::from_stack(state, 3)?;
    let active = bool::from_stack(state, 4)?;
    if !(NONE..=SUSPENDED).contains(&status) || !start_time.is_finite() || start_time < 0.0 {
        return Err(rilua::runtime_error("invalid lobby queue snapshot"));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.game_rules.mainline_lobby = LobbyQueue {
        active,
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

// VERIFIED (r88h310 answer:9-10): all eight members are registered
// in both builds; Forever `EnterQueue` reads `playlistEntry` and
// calls the queue-entry helper opaque `unknown_1423066f0` (FG:529).
// The observable enter effect stays UNKNOWN (answer:62,69): no queue
// state write is retained. Simulator model: record the supplied
// playlist entry in the existing lobby queue state (queued, status
// QUEUED, start time 0) and return no values. Gated on the same
// mainline-enabled flag as abandon (answer:71 pattern); when gated
// off, no state change.
fn enter_queue(state: &mut LuaState) -> LuaResult<u32> {
    let playlist_entry = i32::from_stack(state, 1)?;
    if borrow_state(state)?.game_rules.mainline_lobby_queue_enabled {
        let mut sim = borrow_state_mut(state)?;
        sim.game_rules.mainline_lobby.active = true;
        sim.game_rules.mainline_lobby.playlist = playlist_entry;
        sim.game_rules.mainline_lobby.status = QUEUED;
        sim.game_rules.mainline_lobby.start_time = 0.0;
        sim.game_rules.mainline_lobby.response = None;
    }
    Ok(0)
}

// VERIFIED (r88h310 answer:65, Forever): abandon clears state[8]=0
// and *(state+0x10)=0 (queued and start-time fields); VERIFIED
// (answer:71, Retail): queue->inQueue = 0; queue->state = 0.
// Playlist retention is not decided by the quoted arms.
fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.game_rules.mainline_lobby_queue_enabled {
        clear_queue(state, true)?;
        dispatch_abandoned(state)?;
    }
    Ok(0)
}

fn clear_queue(state: &mut LuaState, clear_start_time: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let queue = &mut sim.game_rules.mainline_lobby;
    queue.active = false;
    queue.status = NONE;
    if clear_start_time {
        queue.start_time = 0.0;
    }
    Ok(())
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
    if borrow_state(state)?.game_rules.mainline_lobby.status != PROPOSED {
        return Ok(0);
    }
    if !accept {
        clear_queue(state, true)?;
        dispatch_abandoned(state)?;
    }
    borrow_state_mut(state)?.game_rules.mainline_lobby.response = Some(accept);
    Ok(0)
}

fn read_response(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.game_rules.mainline_lobby.response;
    state.push(value.map_or(Val::Nil, Val::Bool));
    Ok(1)
}
