use super::model::EventState;
use super::read_id;
use super::timer;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_social::c_api::c_encounter_timeline::queries::count_by_source;
use sim_social::c_api::c_encounter_timeline::queries::current_time;
use sim_social::c_api::c_encounter_timeline::queries::event_list;
use sim_social::c_api::c_encounter_timeline::queries::event_state;
use sim_social::c_api::c_encounter_timeline::queries::event_time;
use sim_social::c_api::c_encounter_timeline::queries::feature_enabled;
use sim_social::c_api::c_encounter_timeline::queries::has_events;
use sim_social::c_api::c_encounter_timeline::queries::info;
use sim_social::c_api::c_encounter_timeline::queries::is_blocked;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let methods: &[(&str, rilua::RustFn)] = &[
        ("GetCurrentTime", current_time),
        ("GetEventInfo", info),
        ("GetEventState", event_state),
        ("GetEventList", event_list),
        ("GetEventCountBySource", count_by_source),
        ("GetEventTimer", event_timer),
        ("GetEventTimeElapsed", |s| event_time(s, false)),
        ("GetEventTimeRemaining", |s| event_time(s, true)),
        ("HasAnyEvents", |s| has_events(s, None)),
        ("HasActiveEvents", |s| {
            has_events(s, Some(EventState::Active))
        }),
        ("HasPausedEvents", |s| {
            has_events(s, Some(EventState::Paused))
        }),
        ("IsEventBlocked", is_blocked),
        ("IsFeatureAvailable", feature_enabled),
        ("IsFeatureEnabled", feature_enabled),
    ];
    for &(name, function) in methods {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn event_timer(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_id(state)?;
    let clock = borrow_state(state)?
        .encounter_timeline
        .events
        .get(&id)
        .map(|event| event.clock.clone());
    let Some(clock) = clock else { return Ok(0) };
    let value = timer::create(state, clock)?;
    state.push(value);
    Ok(1)
}
