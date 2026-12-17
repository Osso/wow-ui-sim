//! Host-owned manual duration clocks; numeric policies are documented as inferred.
use crate::lua_api::methods::{create_string, create_table, table_get, table_set_static};
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table, value::Userdata};
use rilua::{LuaResult, Val, runtime_error};

const METATABLE: &str = "LuaDurationManualClock";

struct ManualClock {
    time: f64,
}

/// INFERRED: optional initialTime (nil/omitted = zero) retains the simulator extension.
/// The later cached factory declaration does not document this extension.
pub(crate) fn create(state: &mut LuaState) -> LuaResult<u32> {
    let input = unwrap_secret(state, stack_val(state, 1))?;
    let time = match input {
        Val::Nil => 0.0,
        value => finite_number(value)?,
    };
    let metatable = ensure_metatable(state)?;
    let env = create_table(state);
    let Val::Table(env_ref) = env else {
        unreachable!()
    };
    let mut clock = Userdata::with_metatable(Box::new(ManualClock { time }), metatable);
    clock.set_env(Some(env_ref));
    let reference = state.gc.alloc_userdata(clock);
    state.push(Val::Userdata(reference));
    Ok(1)
}

fn ensure_metatable(state: &mut LuaState) -> LuaResult<GcRef<Table>> {
    let metatable = rilua::stdlib::new_metatable(state, METATABLE)?;
    if table_get(state, Val::Table(metatable), "__index") == Val::Nil {
        let methods = create_table(state);
        install_methods(state, methods)?;
        let methods_value = methods;
        let index = crate::c_api::luaobject::rust_closure(
            state,
            clock_index,
            "LuaDurationManualClock.index",
            vec![methods_value],
        );
        let newindex = crate::c_api::luaobject::rust_closure(
            state,
            clock_newindex,
            "LuaDurationManualClock.newindex",
            vec![methods_value],
        );
        let type_name = create_string(state, METATABLE);
        let tostring = crate::c_api::luaobject::rust_closure(
            state,
            clock_tostring,
            "LuaDurationManualClock.tostring",
            vec![type_name],
        );
        let mt = Val::Table(metatable);
        table_set_static(state, mt, "__index", index);
        table_set_static(state, mt, "__newindex", newindex);
        table_set_static(state, mt, "__tostring", tostring);
        table_set_static(state, mt, "__metatable", Val::Bool(false));
    }
    Ok(metatable)
}

fn install_methods(state: &mut LuaState, methods: Val) -> LuaResult<()> {
    for (name, method) in [
        ("GetTime", get_time as rilua::RustFn),
        ("SetTime", set_time),
        ("AdvanceTime", advance_time),
        ("RewindTime", rewind_time),
        ("ResetTime", reset_time),
    ] {
        let closure = crate::c_api::luaobject::rust_closure(state, method, name, Vec::new());
        table_set_static(state, methods, name, closure);
    }
    Ok(())
}

fn read_clock(state: &LuaState, value: Val) -> LuaResult<&ManualClock> {
    let Val::Userdata(reference) = value else {
        return Err(runtime_error("expected LuaDurationManualClock receiver"));
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref::<ManualClock>())
        .ok_or_else(|| runtime_error("incompatible LuaDurationManualClock receiver"))
}

fn write_time(state: &mut LuaState, value: Val, time: f64) -> LuaResult<()> {
    let Val::Userdata(reference) = value else {
        return Err(runtime_error("expected LuaDurationManualClock receiver"));
    };
    let clock = state
        .gc
        .userdata
        .get_mut(reference)
        .and_then(|object| object.downcast_mut::<ManualClock>())
        .ok_or_else(|| runtime_error("incompatible LuaDurationManualClock receiver"))?;
    clock.time = time;
    Ok(())
}

fn finite_number(value: Val) -> LuaResult<f64> {
    // INFERRED: finite numbers only, no coercion; negative/fractional values are accepted.
    match value {
        Val::Num(number) if number.is_finite() => Ok(number),
        _ => Err(runtime_error("manual clock requires a finite number")),
    }
}

fn clock_upvalue(state: &mut LuaState, index: usize) -> LuaResult<Val> {
    let Val::Function(reference) = state.stack_get(state.call_stack[state.ci].func) else {
        return Err(runtime_error("missing manual clock closure"));
    };
    let Some(rilua::vm::closure::Closure::Rust(closures)) = state.gc.closures.get(reference) else {
        return Err(runtime_error("invalid manual clock closure"));
    };
    closures
        .upvalues
        .get(index)
        .copied()
        .ok_or_else(|| runtime_error("missing manual clock upvalue"))
}

fn raw_get(state: &LuaState, table: GcRef<Table>, key: Val) -> Val {
    state
        .gc
        .tables
        .get(table)
        .map(|table| table.get(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn string_key(state: &LuaState, key: Val) -> Option<String> {
    let Val::Str(reference) = key else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(reference)
        .and_then(|value| std::str::from_utf8(value.data()).ok().map(str::to_owned))
}

fn clock_index(state: &mut LuaState) -> LuaResult<u32> {
    let receiver = stack_val(state, 1);
    let key = stack_val(state, 2);
    let methods = clock_upvalue(state, 0)?;
    if let Val::Table(methods_ref) = methods {
        let method = raw_get(state, methods_ref, key);
        if method != Val::Nil {
            state.push(method);
            return Ok(1);
        }
    }
    if string_key(state, key).as_deref() == Some("time") {
        let time = read_clock(state, receiver)?.time;
        state.push(Val::Num(time));
        return Ok(1);
    }
    let value = crate::c_api::luaobject::object_env(state, receiver)
        .map(|env| raw_get(state, env, key))
        .unwrap_or(Val::Nil);
    state.push(value);
    Ok(1)
}

fn is_metamethod(key: &str) -> bool {
    matches!(
        key,
        "__eq" | "__index" | "__metatable" | "__newindex" | "__tostring"
    )
}

fn clock_newindex(state: &mut LuaState) -> LuaResult<u32> {
    let receiver = stack_val(state, 1);
    let key = stack_val(state, 2);
    let value = stack_val(state, 3);
    let methods = clock_upvalue(state, 0)?;
    let key_name = string_key(state, key);
    let is_method = match methods {
        Val::Table(methods_ref) => raw_get(state, methods_ref, key) != Val::Nil,
        _ => false,
    };
    if is_method
        || key_name.as_deref() == Some("time")
        || key_name.as_deref().is_some_and(is_metamethod)
    {
        let rendered = key_name.unwrap_or_else(|| key.type_name().to_owned());
        return Err(runtime_error(format!(
            "Attempted to assign to read-only key {rendered}"
        )));
    }
    let Some(env) = crate::c_api::luaobject::object_env(state, receiver) else {
        return Err(runtime_error("missing manual clock fields"));
    };
    if let Some(table) = state.gc.tables.get_mut(env) {
        table.raw_set(key, value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(env);
    Ok(0)
}

fn clock_tostring(state: &mut LuaState) -> LuaResult<u32> {
    let index = match stack_val(state, 1) {
        Val::Userdata(reference) => reference.index(),
        _ => 0,
    };
    let value = create_string(state, &format!("{METATABLE}: 0x{index:x}"));
    state.push(value);
    Ok(1)
}

fn get_time(state: &mut LuaState) -> LuaResult<u32> {
    let time = read_clock(state, stack_val(state, 1))?.time;
    state.push(Val::Num(time));
    Ok(1)
}

#[derive(Clone, Copy)]
enum Mutation {
    Set,
    Advance,
    Rewind,
}

pub(crate) fn authenticate_arguments(state: &LuaState) -> LuaResult<()> {
    for argument in &state.stack[state.base..state.top] {
        unwrap_secret(state, *argument)?;
    }
    Ok(())
}

fn mutate_time(state: &mut LuaState, mutation: Mutation) -> LuaResult<u32> {
    // Authenticate ignored extras too, before numeric or receiver validation.
    authenticate_arguments(state)?;
    let input = unwrap_secret(state, stack_val(state, 2))?;
    let receiver = unwrap_secret(state, stack_val(state, 1))?;
    let number = finite_number(input)?;
    let previous = read_clock(state, receiver)?.time;
    let time = match mutation {
        Mutation::Set => number,
        Mutation::Advance => previous + number,
        Mutation::Rewind => previous - number,
    };
    // INFERRED: reject nonfinite arithmetic results before mutating the clock.
    let time = finite_number(Val::Num(time))?;
    write_time(state, receiver, time)?;
    Ok(0)
}

fn set_time(state: &mut LuaState) -> LuaResult<u32> {
    mutate_time(state, Mutation::Set)
}

fn advance_time(state: &mut LuaState) -> LuaResult<u32> {
    mutate_time(state, Mutation::Advance)
}

fn rewind_time(state: &mut LuaState) -> LuaResult<u32> {
    mutate_time(state, Mutation::Rewind)
}

fn reset_time(state: &mut LuaState) -> LuaResult<u32> {
    write_time(state, stack_val(state, 1), 0.0)?;
    Ok(0)
}
