//! `C_AddOnProfiler.MeasureCall` and its events.
//! The byte counts come from the garbage collector's total, so a call that allocates and
//! frees gives only the net change.

use super::PROFILER_TICKS_PER_SECOND;
use crate::lua_api::methods::{
    borrow_state_mut, call_function_state_multi, create_string, create_table,
    create_table_with_fields, table_set, table_set_num,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::time::Instant;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// A call that runs now, with the events recorded in it.
#[derive(Debug, Clone)]
pub struct MeasuredCall {
    start: Instant,
    start_bytes: usize,
    events: Vec<(String, Measurement)>,
}

#[derive(Debug, Clone, Copy)]
struct Measurement {
    seconds: f64,
    allocated: usize,
    deallocated: usize,
}

impl MeasuredCall {
    fn begin(bytes: usize) -> Self {
        Self {
            start: Instant::now(),
            start_bytes: bytes,
            events: Vec::new(),
        }
    }

    fn measure(&self, bytes: usize) -> Measurement {
        Measurement {
            seconds: self.start.elapsed().as_secs_f64(),
            allocated: bytes.saturating_sub(self.start_bytes),
            deallocated: self.start_bytes.saturating_sub(bytes),
        }
    }
}

/// VERIFIED (clean-room answer 508): the measurement follows the results of the function, also
/// with the profiler off, and an error of the function goes to the caller.
pub(super) fn measure_call(state: &mut LuaState) -> LuaResult<u32> {
    let function = stack_val(state, 1);
    let arguments: Vec<Val> = (state.base + 1..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let call = MeasuredCall::begin(state.gc.total_alloc());
    borrow_state_mut(state)?.measured_calls.push(call);
    let results = call_function_state_multi(state, function, &arguments);
    let bytes = state.gc.total_alloc();
    let call = borrow_state_mut(state)?.measured_calls.pop();
    let results = results?;
    let count = results.len() as u32;
    state.ensure_stack(state.top + results.len() + 1);
    for value in results {
        state.push(value);
    }
    let Some(call) = call else {
        return Ok(count);
    };
    push_results(state, &call, bytes);
    Ok(count + 1)
}

/// Adds the event to each running measured call; without one it does nothing.
pub(super) fn add_event(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let bytes = state.gc.total_alloc();
    for call in &mut borrow_state_mut(state)?.measured_calls {
        let measurement = call.measure(bytes);
        call.events.push((name.clone(), measurement));
    }
    Ok(0)
}

fn push_results(state: &mut LuaState, call: &MeasuredCall, bytes: usize) {
    let total = measurement_fields(call.measure(bytes));
    let table = create_table_with_fields(state, &total);
    state.push(table);
    let events = create_table(state);
    table_set(state, table, "events", events);
    let Val::Table(list) = events else {
        unreachable!("create_table returns a table")
    };
    for (index, (name, measurement)) in call.events.iter().enumerate() {
        let event = create_table_with_fields(state, &measurement_fields(*measurement));
        table_set_num(state, list, (index + 1) as f64, event);
        let name = create_string(state, name);
        table_set(state, event, "name", name);
    }
}

fn measurement_fields(measurement: Measurement) -> [(&'static str, Val); 4] {
    let ticks = (measurement.seconds * PROFILER_TICKS_PER_SECOND).round();
    [
        (
            "elapsedMilliseconds",
            Val::Num(measurement.seconds * MILLISECONDS_PER_SECOND),
        ),
        ("elapsedTicks", Val::Num(ticks)),
        ("allocatedBytes", Val::Num(measurement.allocated as f64)),
        ("deallocatedBytes", Val::Num(measurement.deallocated as f64)),
    ]
}
