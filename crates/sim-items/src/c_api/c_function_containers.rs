//! `LuaFunctionContainer`, the callback objects of the engine, with private lifecycle and GC-traced Lua values.

use crate::c_api::helpers::register_namespace_function_with_flags;
use crate::lua_api::methods::{
    call_function_state, create_string, create_table, registry_get, registry_set, table_get,
    table_set, val_to_string,
};
use crate::lua_api::timer_layout::function_container_data;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::vm::value::Userdata;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::c_function_containers::FIELDS;
pub(crate) use sim_base::c_api::c_function_containers::public_fields;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const BRIDGE: &str = "__wow_function_containers";
const METHODS: &str = "methods";
const METATABLE: &str = "metatable";

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let bridge = create_table(state);
    registry_set(state, BRIDGE, bridge);
    let objects = create_weak_object_map(state);
    table_set(state, bridge, "objects", objects);
    register_methods(state, bridge)?;
    register_metatable(state, bridge)?;
    // Retail 70688 secure-publication table: C_FunctionContainers.CreateCallback, flag 3.
    register_namespace_function_with_flags(
        state,
        "C_FunctionContainers",
        "CreateCallback",
        create_callback,
        3,
    )
}

fn create_weak_object_map(state: &mut LuaState) -> Val {
    let objects = create_table(state);
    let Val::Table(map) = objects else {
        unreachable!()
    };
    let weak = create_table(state);
    let Val::Table(weak) = weak else {
        unreachable!()
    };
    let mode = Val::Str(state.gc.intern_string_static(b"k"));
    table_set(state, Val::Table(weak), "__mode", mode);
    state
        .gc
        .tables
        .get_mut(map)
        .unwrap()
        .set_metatable(Some(weak));
    state.gc.barrier_back(map);
    objects
}

fn register_methods(state: &mut LuaState, bridge: Val) -> LuaResult<()> {
    let methods = create_table(state);
    let Val::Table(table) = methods else {
        unreachable!()
    };
    table_set(state, bridge, METHODS, methods);
    table_set_rust_fn_static(state, table, "Cancel", cancel)?;
    table_set_rust_fn_static(state, table, "IsCancelled", is_cancelled)?;
    table_set_rust_fn_static(state, table, "Invoke", invoke)?;
    let invoker = table_get(state, methods, "Invoke");
    table_set(state, bridge, "invoke", invoker);
    Ok(())
}

fn register_metatable(state: &mut LuaState, bridge: Val) -> LuaResult<()> {
    let metatable = create_table(state);
    let Val::Table(table) = metatable else {
        unreachable!()
    };
    table_set(state, bridge, METATABLE, metatable);
    table_set_rust_fn_static(state, table, "__index", index)?;
    table_set_rust_fn_static(state, table, "__newindex", newindex)?;
    table_set_rust_fn_static(state, table, "__eq", equals)?;
    table_set_rust_fn_static(state, table, "__tostring", tostring)?;
    table_set(state, metatable, "__metatable", Val::Bool(false));
    Ok(())
}

fn bridge_member(state: &mut LuaState, key: &str) -> Val {
    let bridge = registry_get(state, BRIDGE);
    table_get(state, bridge, key)
}

fn create_callback(state: &mut LuaState) -> LuaResult<u32> {
    let callback = validate_callback(state)?;
    let Val::Table(metatable) = bridge_member(state, METATABLE) else {
        return Err(runtime_error("missing callback metatable"));
    };
    let object = Val::Userdata(
        state
            .gc
            .alloc_userdata(Userdata::with_metatable(Box::new(()), metatable)),
    );
    state.push(object);
    let backing = create_table(state);
    let fields = create_table(state);
    table_set(state, backing, FIELDS, fields);
    table_set(state, backing, "_callback", callback);
    table_set(state, backing, "_cancelled", Val::Bool(false));
    let objects = bridge_member(state, "objects");
    state.settable(objects, object, backing)?;
    Ok(1)
}

fn validate_callback(state: &LuaState) -> LuaResult<Val> {
    let callback = stack_val(state, 1);
    let Val::Function(function) = callback else {
        return Err(invalid_callback(state));
    };
    let valid = state
        .gc
        .closures
        .get(function)
        .is_some_and(|closure| closure.is_lua());
    if !valid {
        return Err(invalid_callback(state));
    }
    Ok(callback)
}

fn invalid_callback(state: &LuaState) -> rilua::LuaError {
    plain_usage_error(state, "Usage: C_FunctionContainers.CreateCallback(func)")
}

fn read_backing(state: &mut LuaState) -> LuaResult<Val> {
    function_container_data(state, stack_val(state, 1))
        .map(|(_, backing, _)| backing)
        .ok_or_else(|| runtime_error("expected FunctionContainer"))
}

fn index(state: &mut LuaState) -> LuaResult<u32> {
    let key = stack_val(state, 2);
    let methods = bridge_member(state, METHODS);
    let method = state.gettable(methods, key)?;
    let value = if method == Val::Nil {
        let backing = read_backing(state)?;
        let fields = public_fields(state, backing);
        state.gettable(fields, key)?
    } else {
        method
    };
    state.push(value);
    Ok(1)
}

fn is_metamethod(key: &str) -> bool {
    matches!(
        key,
        "__eq" | "__index" | "__metatable" | "__newindex" | "__tostring"
    )
}

fn newindex(state: &mut LuaState) -> LuaResult<u32> {
    let key = stack_val(state, 2);
    let value = stack_val(state, 3);
    let methods = bridge_member(state, METHODS);
    let key_name = val_to_string(state, key).unwrap_or_else(|| key.type_name().to_owned());
    if state.gettable(methods, key)? != Val::Nil || is_metamethod(&key_name) {
        return Err(runtime_error(format!(
            "Attempted to assign to read-only key {key_name}"
        )));
    }
    let backing = read_backing(state)?;
    let fields = public_fields(state, backing);
    state.settable(fields, key, value)?;
    Ok(0)
}

fn tostring(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(backing) = read_backing(state)? else {
        return Err(runtime_error("missing function container backing"));
    };
    let index = backing.index();
    let value = create_string(state, &format!("LuaFunctionContainer: 0x{index:x}"));
    state.push(value);
    Ok(1)
}

fn equals(state: &mut LuaState) -> LuaResult<u32> {
    let a = stack_val(state, 1);
    let b = stack_val(state, 2);
    let a = function_container_data(state, a).map(|(_, backing, _)| backing);
    let b = function_container_data(state, b).map(|(_, backing, _)| backing);
    state.push(Val::Bool(a.is_some() && a == b));
    Ok(1)
}

fn cancel(state: &mut LuaState) -> LuaResult<u32> {
    let backing = read_backing(state)?;
    table_set(state, backing, "_cancelled", Val::Bool(true));
    let Val::Table(handles) = table_get(state, backing, "_timerHandles") else {
        return Ok(0);
    };
    for i in 1.. {
        let handle = state.gc.tables.get(handles).unwrap().get_int(i);
        if handle == Val::Nil {
            break;
        }
        let cancel = table_get(state, handle, "Cancel");
        call_function_state(state, cancel, &[handle])?;
    }
    Ok(0)
}

fn is_cancelled(state: &mut LuaState) -> LuaResult<u32> {
    let backing = read_backing(state)?;
    let cancelled = table_get(state, backing, "_cancelled");
    state.push(cancelled);
    Ok(1)
}

fn invoke(state: &mut LuaState) -> LuaResult<u32> {
    let backing = read_backing(state)?;
    if table_get(state, backing, "_cancelled") == Val::Bool(true) {
        return Ok(0);
    }
    let callback = table_get(state, backing, "_callback");
    let args = (state.base + 1..state.top)
        .map(|index| state.stack_get(index))
        .collect::<Vec<_>>();
    call_function_state(state, callback, &args)?;
    Ok(0)
}
