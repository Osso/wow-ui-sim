//! Live explicit profiling snapshots; no automatic timing or native attribution.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetEventCPUUsage", event_cpu_usage)?;
    LuaApiMut::register_function(lua, "GetFunctionCPUUsage", function_cpu_usage)?;
    LuaApiMut::register_function(lua, "GetScriptCPUUsage", script_cpu_usage)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetProfilingSnapshot", set_profiling_snapshot)
}

#[cfg(feature = "client-wowforever")]
fn snapshot_value(state: &LuaState, index: i32) -> LuaResult<f64> {
    let value = crate::lua_bridge::stack_val(state, index);
    match value {
        Val::Num(value) if value.is_finite() && value >= 0.0 => Ok(value),
        _ => Err(rilua::runtime_error(
            "SetProfilingSnapshot: expected nonnegative finite number",
        )),
    }
}

#[cfg(feature = "client-wowforever")]
fn set_profiling_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let input = crate::lua_api::performance_inputs::PerformanceInputs {
        event_time: snapshot_value(state, 1)?,
        event_count: snapshot_value(state, 2)?,
        function_time: snapshot_value(state, 3)?,
        function_count: snapshot_value(state, 4)?,
        script_usage: snapshot_value(state, 5)?,
    };
    crate::lua_api::methods::borrow_state_mut(state)?.performance_inputs = input;
    Ok(0)
}

/// INFERRED NeverSecret: cache omits argument policy; all extras are checked.
fn reject_secret_arguments(state: &LuaState) -> LuaResult<()> {
    for value in state.stack.iter().take(state.top).skip(state.base) {
        if rilua::table_security::is_secret_value(state, *value) {
            return Err(rilua::runtime_error(
                "profiling queries do not accept secret arguments",
            ));
        }
    }
    Ok(())
}

fn event_cpu_usage(state: &mut LuaState) -> LuaResult<u32> {
    reject_secret_arguments(state)?;
    let (time, count) = {
        let sim = borrow_state(state)?;
        (
            sim.performance_inputs.event_time,
            sim.performance_inputs.event_count,
        )
    };
    state.push(Val::Num(time));
    state.push(Val::Num(count));
    Ok(2)
}

fn function_cpu_usage(state: &mut LuaState) -> LuaResult<u32> {
    reject_secret_arguments(state)?;
    let (time, count) = {
        let sim = borrow_state(state)?;
        (
            sim.performance_inputs.function_time,
            sim.performance_inputs.function_count,
        )
    };
    state.push(Val::Num(time));
    state.push(Val::Num(count));
    Ok(2)
}

fn script_cpu_usage(state: &mut LuaState) -> LuaResult<u32> {
    reject_secret_arguments(state)?;
    let result = borrow_state(state)?.performance_inputs.script_usage;
    state.push(Val::Num(result));
    Ok(1)
}
