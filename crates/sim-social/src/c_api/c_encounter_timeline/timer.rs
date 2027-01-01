//! Independent duration wrappers share an event clock; retained clocks freeze at termination.
use super::model::EventClock;
use crate::lua_api::methods::call_function_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::cell::RefCell;
use std::rc::Rc;

pub struct TimelineClock(pub Rc<RefCell<EventClock>>);

pub fn initialize(state: &mut LuaState, timer: Val, clock: Val, duration: f64) -> LuaResult<()> {
    for (method, arguments) in [
        (
            "SetTimeFromStart",
            vec![timer, Val::Num(0.0), Val::Num(duration)],
        ),
        ("SetClock", vec![timer, clock]),
    ] {
        let key = state.gc.intern_string(method.as_bytes());
        let function = state.gettable(timer, Val::Str(key))?;
        call_function_state(state, function, &arguments)?;
    }
    Ok(())
}

pub fn read_clock(state: &mut LuaState) -> LuaResult<u32> {
    let key = state.gc.intern_string(b"time");
    if stack_val(state, 2) != Val::Str(key) {
        state.push(Val::Nil);
        return Ok(1);
    }
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error("timeline clock requires userdata"));
    };
    let elapsed = state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref::<TimelineClock>())
        .ok_or_else(|| runtime_error("invalid timeline clock"))?
        .0
        .borrow()
        .elapsed();
    state.push(Val::Num(elapsed));
    Ok(1)
}
