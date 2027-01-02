//! The trigger of the legacy tutorials and the neighbors of a seen one
//! (docs/specs/legacy-tutorial-requests.md).
use crate::lua_api::globals::missing_surface::tutorial;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "TriggerTutorial", trigger_tutorial)?;
    LuaApiMut::register_function(
        lua,
        "GetPrevCompleatedTutorial",
        get_prev_completed_tutorial,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetNextCompleatedTutorial",
        get_next_completed_tutorial,
    )?;
    Ok(())
}

fn get_prev_completed_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetPrevCompleatedTutorial(\"tutorial\")";
    push_after_neighbor(state, USAGE, |position| position.checked_sub(1), u32::MAX)
}

fn get_next_completed_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetNextCompleatedTutorial(\"tutorial\")";
    push_after_neighbor(
        state,
        USAGE,
        |position| position.checked_add(1),
        tutorial::LAST_TUTORIAL_ID,
    )
}

/// Answers 255 and 256, VERIFIED for Mists and Retail, INFERRED for the others: walks the seen
/// tutorials in their order, and returns no value at an end, for a tutorial that is not in the
/// list, or for the neighbor `excluded`.
///
/// The result is the ID of the neighbor PLUS 1. This is an error of the native client, not of
/// this function: with 5 and 9 in the list, `Next(5)` is 10 and `Prev(9)` is 6. Keep it.
fn push_after_neighbor(
    state: &mut LuaState,
    usage: &str,
    neighbor_of: fn(usize) -> Option<usize>,
    excluded: u32,
) -> LuaResult<u32> {
    let Val::Num(tutorial_id) = stack_val(state, 1) else {
        return Err(plain_usage_error(state, usage));
    };
    let tutorial_id = tutorial_id.trunc();
    let neighbor = {
        let seen = &borrow_state(state)?.seen_tutorial_order;
        seen.iter()
            .position(|id| f64::from(*id) == tutorial_id)
            .and_then(neighbor_of)
            .and_then(|position| seen.get(position).copied())
            .filter(|id| *id != excluded)
    };
    let Some(neighbor) = neighbor else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(neighbor) + 1.0));
    Ok(1)
}

/// Whether `TriggerTutorial` marks a tutorial as seen before it sends the event. Answer 255:
/// VERIFIED for Mists (it does) and Retail (it does not). INFERRED: Era and Anniversary follow
/// Mists; PTR, Forever and Wrath follow Retail. The windows agree: those of Wrath and Retail
/// drop a seen tutorial, the one of Mists, Era and Anniversary does not ask.
const EVENT_MARKS_TUTORIAL: bool = cfg!(classic_client_api);

/// Answer 255: without the event (`showTutorials` is zero) every client marks the tutorial.
fn trigger_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    let Some(tutorial_id) = tutorial::tutorial_id(state, tutorial::TRIGGER_USAGE)? else {
        return Ok(0);
    };
    let sends_event = {
        let mut sim = borrow_state_mut(state)?;
        if sim.triggered_tutorials.contains(&tutorial_id) {
            return Ok(0);
        }
        let sends_event = tutorial::tutorials_enabled(&sim);
        if EVENT_MARKS_TUTORIAL || !sends_event {
            tutorial::flag(&mut sim, tutorial_id);
        }
        sends_event
    };
    if sends_event {
        // INFERRED: the arguments are the tutorial and `forceShow`.
        let args = [Val::Num(f64::from(tutorial_id)), Val::Bool(false)];
        dispatch_event_now(state, "TUTORIAL_TRIGGER", &args)?;
    }
    Ok(0)
}
