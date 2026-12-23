//! Events the simulator sends to the UI.
//!
//! A producer that holds the Lua state calls [`signal`] at the call. A producer
//! that only holds `SimState`, or that stands for a later server reply, pushes
//! into `SimState::events`, and [`deliver_queued`] signals it at the next timer
//! pass. See `docs/event-system.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::EventArg;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Queued or signalled events that no Classic client documents or registers.
const MAINLINE_ONLY: &[&str] = &[
    "ANIMA_DIVERSION_CLOSE",
    "ANIMA_DIVERSION_OPEN",
    "ANIMA_DIVERSION_TALENT_UPDATED",
    "INPUT_DEVICE_INTERFACE_TRANSITION",
    "NEW_WARBAND_SCENE_ADDED",
    "WARBAND_SCENE_FAVORITES_UPDATED",
];

/// Wrath 3.3.5a names neither event on the left. Its UI listens for the events
/// on the right, which carry no payload. INFERRED: the choice and order.
const WRATH_REPLACEMENTS: &[(&str, &[&str])] = &[
    (
        "GROUP_ROSTER_UPDATE",
        &["PARTY_MEMBERS_CHANGED", "RAID_ROSTER_UPDATE"],
    ),
    ("INSPECT_READY", &["INSPECT_TALENT_READY"]),
];

/// Signal `name` now. A client that does not know the event receives nothing.
pub(crate) fn signal(state: &mut LuaState, name: &str, args: &[EventArg]) -> LuaResult<()> {
    let saved_top = state.top;
    let values: Vec<Val> = args.iter().map(|arg| root_argument(state, arg)).collect();
    let result = signal_rooted(state, name, &values);
    state.top = saved_top;
    result
}

/// [`signal`] for arguments that the caller already holds on the Lua stack.
pub(crate) fn signal_rooted(state: &mut LuaState, name: &str, args: &[Val]) -> LuaResult<()> {
    if let Some(replacements) = wrath_replacements(name) {
        return replacements
            .iter()
            .try_for_each(|replacement| dispatch_event_now(state, replacement, &[]));
    }
    if !client_knows_event(name) {
        return Ok(());
    }
    dispatch_event_now(state, name, args)
}

/// Signal the events that were queued before this call, oldest first. An event
/// that a listener queues waits for the next call, so one delivery always ends.
pub(crate) fn deliver_queued(state: &mut LuaState) -> LuaResult<()> {
    let batch = borrow_state_mut(state)?.events.drain();
    for event in batch {
        signal(state, &event.name, &event.args)?;
    }
    Ok(())
}

fn wrath_replacements(name: &str) -> Option<&'static [&'static str]> {
    if ACTIVE != ClientProfile::Wrath {
        return None;
    }
    WRATH_REPLACEMENTS
        .iter()
        .find(|(modern, _)| *modern == name)
        .map(|(_, replacements)| *replacements)
}

fn client_knows_event(name: &str) -> bool {
    let mainline = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    crate::event::is_valid_event(name) && (mainline || !MAINLINE_ONLY.contains(&name))
}

/// Keep each value on the stack so that a collection during dispatch keeps it.
fn root_argument(state: &mut LuaState, arg: &EventArg) -> Val {
    let value = match arg {
        EventArg::String(text) => create_string(state, text),
        EventArg::Number(number) => Val::Num(*number),
        EventArg::Boolean(flag) => Val::Bool(*flag),
        EventArg::Nil => Val::Nil,
    };
    state.push(value);
    value
}
