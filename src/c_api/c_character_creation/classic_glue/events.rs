//! Events the Classic character screens receive after their request returns.

use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Event argument held by value, so no Lua object outlives the request.
#[derive(Debug)]
pub(crate) enum EventArg {
    Nil,
    Bool(bool),
    Number(f64),
    Text(String),
}

#[derive(Debug)]
pub(crate) struct GlueEvent {
    name: &'static str,
    args: Vec<EventArg>,
}

/// Queue `name` for the next timer pass, in request order.
pub(crate) fn defer(
    state: &mut LuaState,
    name: &'static str,
    args: Vec<EventArg>,
) -> LuaResult<()> {
    borrow_state_mut(state)?
        .classic_creation
        .pending_events
        .push_back(GlueEvent { name, args });
    defer_rust_event(state, dispatch_next, "classic-glue-event").map(|_| ())
}

fn dispatch_next(state: &mut LuaState) -> LuaResult<u32> {
    let event = borrow_state_mut(state)?
        .classic_creation
        .pending_events
        .pop_front();
    if let Some(event) = event {
        let args: Vec<Val> = event.args.iter().map(|arg| to_val(state, arg)).collect();
        fire_named_event_state(state, event.name, &args);
    }
    Ok(0)
}

fn to_val(state: &mut LuaState, arg: &EventArg) -> Val {
    match arg {
        EventArg::Nil => Val::Nil,
        EventArg::Bool(value) => Val::Bool(*value),
        EventArg::Number(value) => Val::Num(*value),
        EventArg::Text(value) => create_string(state, value),
    }
}
