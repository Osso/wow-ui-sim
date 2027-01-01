//! Encounter timeline state of every client, deterministic tracks, filters, and owned Edit Mode previews.
use sim_social::c_api::c_encounter_timeline::announce_added;
pub(crate) use sim_social::c_api::c_encounter_timeline::begin_tick;
use sim_social::c_api::c_encounter_timeline::cancel_all;
use sim_social::c_api::c_encounter_timeline::change;
pub(crate) use sim_social::c_api::c_encounter_timeline::end_tick;
pub(super) use sim_social::c_api::c_encounter_timeline::read_id;
mod filter;
mod model;
mod preview;
mod queries;
mod request;
mod timer;
mod tracks;
mod view;
mod visuals;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use model::EventState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_EncounterTimeline")?;
    table_set_rust_fn_static(state, namespace, "AddScriptEvent", add)?;
    table_set_rust_fn_static(state, namespace, "CancelAllScriptEvents", cancel_all)?;
    table_set_rust_fn_static(state, namespace, "CancelScriptEvent", |s| {
        change(s, EventState::Canceled)
    })?;
    table_set_rust_fn_static(state, namespace, "FinishScriptEvent", |s| {
        change(s, EventState::Finished)
    })?;
    table_set_rust_fn_static(state, namespace, "PauseScriptEvent", |s| {
        change(s, EventState::Paused)
    })?;
    table_set_rust_fn_static(state, namespace, "ResumeScriptEvent", |s| {
        change(s, EventState::Active)
    })?;
    queries::register(state, namespace)?;
    tracks::register(state, namespace)?;
    visuals::register(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "GetSortedEventList", filter::sorted_list)?;
    table_set_rust_fn_static(state, namespace, "GetViewType", view::get)?;
    table_set_rust_fn_static(state, namespace, "SetViewType", view::set)?;
    table_set_rust_fn_static(state, namespace, "AddEditModeEvents", preview::add)?;
    table_set_rust_fn_static(state, namespace, "CancelEditModeEvents", preview::cancel)
}

fn add(state: &mut LuaState) -> LuaResult<u32> {
    let (info, paused) = request::read(state)?;
    let id = borrow_state_mut(state)?
        .encounter_timeline
        .add(info, paused)
        .ok_or_else(|| runtime_error("script event ID space exhausted"))?;
    announce_added(state, id)?;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}
