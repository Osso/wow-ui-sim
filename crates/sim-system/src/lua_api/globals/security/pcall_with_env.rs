//! `pcallwithenv(f, env, ...)`: a protected call of `f` with `env` as its environment.
//! Evidence: answer 375 a1-a8, `docs/specs/pcallwithenv.md`.

use rilua::vm::closure::Closure;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

use crate::lua_api::script_helpers::protected_call_state;
use crate::lua_bridge::stack_val;

const USAGE: &str = "Usage: local success, ... = pcallwithenv(f, env, [args...])";
const PROTECTED: &str = "cannot use pcallwithenv on a function with a protected environment";

pub(super) fn pcallwithenv(state: &mut LuaState) -> LuaResult<u32> {
    let (Val::Function(function), Val::Table(env)) = (stack_val(state, 1), stack_val(state, 2))
    else {
        return Err(plain_usage_error(state, USAGE));
    };
    let args: Vec<Val> = ((state.base + 2)..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let saved = lua_environment(state, function);
    if let Some(saved) = saved {
        if has_protected_environment(state, saved) {
            return Err(runtime_error(PROTECTED));
        }
        // The stack keeps the saved environment alive during the call.
        state.push(Val::Table(saved));
        set_environment(state, function, env);
    }
    let result = protected_call_state(state, Val::Function(function), &args);
    if let Some(saved) = saved {
        set_environment(state, function, saved);
    }
    Ok(push_result(state, result))
}

/// The environment of a Lua function; a native function has none to replace.
fn lua_environment(state: &LuaState, function: GcRef<Closure>) -> Option<GcRef<Table>> {
    match state.gc.closures.get(function) {
        Some(Closure::Lua(closure)) => Some(closure.env),
        _ => None,
    }
}

fn has_protected_environment(state: &mut LuaState, env: GcRef<Table>) -> bool {
    let key = state.gc.intern_string_static(b"__environment");
    let tables = &state.gc.tables;
    tables
        .get(env)
        .and_then(Table::metatable)
        .and_then(|metatable| tables.get(metatable))
        .is_some_and(|metatable| metatable.get_str(key, &state.gc.string_arena) != Val::Nil)
}

fn set_environment(state: &mut LuaState, function: GcRef<Closure>, env: GcRef<Table>) {
    if let Some(Closure::Lua(closure)) = state.gc.closures.get_mut(function) {
        closure.env = env;
    }
    if let Some(color) = state.gc.closures.color(function) {
        state.gc.barrier_forward_val(color, Val::Table(env));
    }
}

fn push_result(state: &mut LuaState, result: Result<Vec<Val>, Val>) -> u32 {
    let (success, values) = match result {
        Ok(values) => (true, values),
        Err(error) => (false, vec![error]),
    };
    state.push(Val::Bool(success));
    for value in &values {
        state.push(*value);
    }
    1 + values.len() as u32
}
