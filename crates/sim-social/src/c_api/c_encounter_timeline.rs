//! Encounter timeline state of every client, deterministic tracks, filters, and owned Edit Mode previews.
pub mod filter;
mod layout;
mod model;
mod notifications;
pub mod preview;
pub mod queries;
pub mod timer;
pub mod tracks;
pub mod view;
pub mod visuals;

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use model::EventState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn announce_added(state: &mut LuaState, id: u32) -> LuaResult<()> {
    let changes = layout::refresh(&mut borrow_state_mut(state)?.encounter_timeline);
    let info = borrow_state(state)?.encounter_timeline.events[&id]
        .info
        .clone();
    let value = queries::info_table(state, &info);
    state.push(value);
    let result = dispatch_event_now(state, "ENCOUNTER_TIMELINE_EVENT_ADDED", &[value]);
    state.pop();
    result?;
    notifications::emit(state, changes)?;
    dispatch_event_now(state, "ENCOUNTER_TIMELINE_STATE_UPDATED", &[])
}

pub fn read_id(state: &LuaState) -> LuaResult<u32> {
    match stack_val(state, 1) {
        Val::Num(id) if (0.0..=f64::from(u32::MAX)).contains(&id) && id.fract() == 0.0 => {
            Ok(id as u32)
        }
        _ => Err(runtime_error(
            "timeline event ID must be a nonnegative integer",
        )),
    }
}

pub fn change(state: &mut LuaState, next: EventState) -> LuaResult<u32> {
    let id = read_id(state)?;
    let script = borrow_state(state)?
        .encounter_timeline
        .events
        .get(&id)
        .is_some_and(|event| event.info.source == 1);
    if script {
        transition(state, id, next)?;
    }
    Ok(0)
}

fn transition(state: &mut LuaState, id: u32, next: EventState) -> LuaResult<()> {
    let changed = borrow_state_mut(state)?
        .encounter_timeline
        .transition(id, next);
    if changed {
        let changes = layout::refresh(&mut borrow_state_mut(state)?.encounter_timeline);
        dispatch_event_now(
            state,
            "ENCOUNTER_TIMELINE_EVENT_STATE_CHANGED",
            &[Val::Num(f64::from(id))],
        )?;
        notifications::emit(state, changes)?;
        dispatch_event_now(state, "ENCOUNTER_TIMELINE_STATE_UPDATED", &[])?;
    }
    Ok(())
}

pub fn cancel_all(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .encounter_timeline
        .events
        .iter()
        .filter_map(|(&id, event)| (event.info.source == 1).then_some(id))
        .collect::<Vec<_>>();
    for id in ids {
        transition(state, id, EventState::Canceled)?;
    }
    Ok(0)
}

pub fn begin_tick(state: &mut LuaState, elapsed: f64) -> LuaResult<()> {
    if !elapsed.is_finite() || elapsed < 0.0 {
        return Err(runtime_error(
            "timeline tick must be finite and nonnegative",
        ));
    }
    let ids = borrow_state_mut(state)?
        .encounter_timeline
        .begin_tick(elapsed);
    for id in ids {
        let active = borrow_state(state)?
            .encounter_timeline
            .events
            .get(&id)
            .is_some_and(|event| event.state == EventState::Active);
        if active {
            transition(state, id, EventState::Finished)?;
        }
    }
    notifications::refresh(state)
}

pub fn end_tick(state: &mut LuaState) -> LuaResult<()> {
    let ids = borrow_state(state)?.encounter_timeline.expired_ids();
    for id in ids {
        let removed = borrow_state_mut(state)?
            .encounter_timeline
            .events
            .remove(&id)
            .is_some();
        if removed {
            notifications::refresh(state)?;
            dispatch_event_now(
                state,
                "ENCOUNTER_TIMELINE_EVENT_REMOVED",
                &[Val::Num(f64::from(id))],
            )?;
            dispatch_event_now(state, "ENCOUNTER_TIMELINE_STATE_UPDATED", &[])?;
        }
    }
    Ok(())
}
