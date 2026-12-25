//! The trigger of the legacy tutorials and the neighbors of a seen one
//! (docs/specs/legacy-tutorial-requests.md).
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::missing_surface::tutorial;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "TriggerTutorial", trigger_tutorial)?;
    // The window of Mists, Era and Anniversary has no buttons for the previous and next one.
    if ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Wrath {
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
    }
    Ok(())
}

// INFERRED, R88fh (native evidence pending): nearest flagged tutorial ID below id.
fn get_prev_completed_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    publish_neighbor(state, true)
}

// INFERRED, R88fh (native evidence pending): nearest flagged tutorial ID above id.
fn get_next_completed_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    publish_neighbor(state, false)
}

fn publish_neighbor(state: &mut LuaState, previous: bool) -> LuaResult<u32> {
    let tutorial_id = i32::from_stack(state, 1)?;
    let value = {
        let flags = &borrow_state(state)?.tutorial_flags;
        let neighbor = flags.iter().copied().map(|id| id as i32).filter(|id| {
            if previous {
                *id < tutorial_id
            } else {
                *id > tutorial_id
            }
        });
        if previous {
            neighbor.max()
        } else {
            neighbor.min()
        }
    };

    match value {
        Some(value) => state.push(Val::Num(value as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// Answer 253, VERIFIED for Mists and INFERRED for the other clients: a tutorial that was not
/// triggered before is marked, and the event follows only while `showTutorials` is not zero.
/// The mark is not the flag that `IsTutorialFlagged` reads: the stock window drops a flagged
/// tutorial (Wrath `TutorialFrame.lua:816`).
fn trigger_tutorial(state: &mut LuaState) -> LuaResult<u32> {
    let Some(tutorial_id) = tutorial::tutorial_id(state, tutorial::TRIGGER_USAGE)? else {
        return Ok(0);
    };
    let is_new = borrow_state_mut(state)?
        .triggered_tutorials
        .insert(tutorial_id);
    if is_new && tutorial::tutorials_enabled(&borrow_state(state)?) {
        // INFERRED: the arguments are the tutorial and `forceShow`.
        let args = [Val::Num(f64::from(tutorial_id)), Val::Bool(false)];
        dispatch_event_now(state, "TUTORIAL_TRIGGER", &args)?;
    }
    Ok(0)
}
