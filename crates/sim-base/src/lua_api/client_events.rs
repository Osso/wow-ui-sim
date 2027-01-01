//! Events the simulator sends to the UI.
//!
//! A producer that holds the Lua state calls [`signal`] at the call. A producer
//! that only holds `SimState`, or that stands for a later server reply, pushes
//! into `SimState::events`, and [`deliver_queued`] signals it at the next timer
//! pass. See `docs/event-system.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::EventArg;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::create_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Queued or signalled events that Wrath does not have; it has no event list that refuses them.
const MAINLINE_ONLY: &[&str] = &[
    "ANIMA_DIVERSION_CLOSE",
    "ANIMA_DIVERSION_OPEN",
    "ANIMA_DIVERSION_TALENT_UPDATED",
    "INPUT_DEVICE_INTERFACE_TRANSITION",
    "NEW_WARBAND_SCENE_ADDED",
    "WARBAND_SCENE_FAVORITES_UPDATED",
];

/// Wrath 3.3.5a does not name the event on the left. Its UI listens for the event
/// on the right, which carries no payload. INFERRED: the choice. The roster events
/// replace `GROUP_ROSTER_UPDATE` in `wrath_globals/roster_events.rs`.
const WRATH_REPLACEMENTS: &[(&str, &[&str])] = &[("INSPECT_READY", &["INSPECT_TALENT_READY"])];

/// Signal `name` now. A client that does not know the event receives nothing.
pub fn signal(state: &mut LuaState, name: &str, args: &[EventArg]) -> LuaResult<()> {
    let saved_top = state.top;
    let values: Vec<Val> = args.iter().map(|arg| root_argument(state, arg)).collect();
    let result = signal_rooted(state, name, &values);
    state.top = saved_top;
    result
}

/// [`signal`] for arguments that the caller already holds on the Lua stack.
pub fn signal_rooted(state: &mut LuaState, name: &str, args: &[Val]) -> LuaResult<()> {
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
    crate::event::is_valid_event(name)
        && (ACTIVE != ClientProfile::Wrath || !MAINLINE_ONLY.contains(&name))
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
