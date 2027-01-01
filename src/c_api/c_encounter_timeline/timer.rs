//! Independent duration wrappers share an event clock; retained clocks freeze at termination.
use super::model::EventClock;
use crate::lua_api::globals::lua_duration_object::new_duration_object_value;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::{state::LuaState, value::Userdata};
use sim_social::c_api::c_encounter_timeline::timer::TimelineClock;
use sim_social::c_api::c_encounter_timeline::timer::initialize;
use sim_social::c_api::c_encounter_timeline::timer::read_clock;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) fn create(state: &mut LuaState, clock: Rc<RefCell<EventClock>>) -> LuaResult<Val> {
    let duration = clock.borrow().duration;
    let metatable = rilua::stdlib::new_metatable(state, "EncounterTimelineClock")?;
    table_set_rust_fn_static(state, metatable, "__index", read_clock)?;
    let value = Userdata::with_metatable(Box::new(TimelineClock(clock)), metatable);
    let clock = Val::Userdata(state.gc.alloc_userdata(value));
    // Keep allocations rooted across normal Lua method dispatch and reentrant GC.
    state.push(clock);
    let timer = new_duration_object_value(state);
    state.push(timer);
    let result = initialize(state, timer, clock, duration);
    state.pop();
    state.pop();
    result.map(|()| timer)
}
