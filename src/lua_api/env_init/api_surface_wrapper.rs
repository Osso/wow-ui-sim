//! Limit the published functions to the product API surface represented by wowless
//! (`docs/specs/native-name-gate.md`). Declared API functions stay Rust C closures;
//! names of the keep list become Lua closures; each other name is removed.

use crate::lua_api::methods::{registry_get, registry_table_or_create, table_get, table_set};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::LuaApiMut;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::sync::atomic::{AtomicU64, Ordering};

const SOURCE: &str = include_str!("api_surface_wrapper.lua");
const ORIGINALS_KEY: &str = "__wow_declared_lua_originals";
const FORWARDER_NAME_PREFIX: &str = "declared_lua_api:";
static NEXT_ORIGINAL_ID: AtomicU64 = AtomicU64::new(1);

fn wrapper_enabled() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

pub(crate) fn wraps_declared_lua(name: &str) -> bool {
    wrapper_enabled() && sim_data_profile::api_profile::contains(name)
}

pub(super) fn wrap_undeclared_c_functions(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !wrapper_enabled() {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "__wow_api_declared", declared)?;
    LuaApiMut::register_function(lua, "__wow_api_namespaces", namespaces)?;
    LuaApiMut::register_function(lua, "__wow_api_is_lua_function", is_lua_function)?;
    LuaApiMut::register_function(lua, "__wow_wrap_declared_lua", wrap_declared_lua)?;
    LuaApiMut::register_function(lua, "__wow_api_keeps", keeps)?;
    let wrapper = lua.load_bytes(SOURCE.as_bytes(), "@api_surface_wrapper.lua")?;
    let secure_tooltip_info = ptr_secure_tooltip_info(lua.state_mut())?;
    lua.call_function(&wrapper, &[secure_tooltip_info])?;
    LuaApiMut::set_global_val(lua, "__wow_api_declared", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_api_namespaces", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_api_is_lua_function", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_wrap_declared_lua", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_api_keeps", Val::Nil)?;
    Ok(())
}

/// The secure `C_TooltipInfo` of PTR (`c_tooltip_info_aura_instance::link_ptr_secure_table`):
/// a name that leaves the public table must leave it too.
fn ptr_secure_tooltip_info(state: &mut LuaState) -> LuaResult<Val> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Ptr {
        return Ok(Val::Nil);
    }
    crate::c_api::ensure_secure_namespace(state, "C_TooltipInfo").map(Val::Table)
}

fn declared(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    // Forever's completed-module require is an alias of the declared import.
    let api_name = if name == "require" && crate::lua_api::addon_modules::publishes_require() {
        "import"
    } else {
        name.as_str()
    };
    state.push(Val::Bool(wraps_declared_lua(api_name)));
    Ok(1)
}

/// Whether an undeclared name stays. A `__` name is internal to the simulator.
fn keeps(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let member = name.rsplit('.').next().unwrap_or(&name);
    let keep = member.starts_with("__") || sim_data_profile::native_keep::contains(&name);
    state.push(Val::Bool(keep));
    Ok(1)
}

fn namespaces(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_table;
    let table = create_table(state);
    for (index, name) in sim_data_profile::api_profile::API_NAMESPACES
        .iter()
        .enumerate()
    {
        let value = crate::lua_api::methods::create_string_static(state, *name);
        crate::c_api::helpers::set_table_array(state, table, index as i64 + 1, value);
    }
    state.push(table);
    Ok(1)
}

/// Accept exactly the functions that `coroutine.create` accepts, without making a coroutine.
fn is_lua_function(state: &mut LuaState) -> LuaResult<u32> {
    let is_lua = match stack_val(state, 1) {
        Val::Function(reference) => {
            matches!(state.gc.closures.get(reference), Some(Closure::Lua(_)))
        }
        _ => false,
    };
    state.push(Val::Bool(is_lua));
    Ok(1)
}

fn wrap_declared_lua(state: &mut LuaState) -> LuaResult<u32> {
    let function = stack_val(state, 1);
    let id = NEXT_ORIGINAL_ID.fetch_add(1, Ordering::Relaxed);
    let key = id.to_string();
    let originals = registry_table_or_create(state, ORIGINALS_KEY);
    table_set(state, originals, &key, function);
    let name = format!("{FORWARDER_NAME_PREFIX}{id}");
    let closure = RustClosure::new(forward_to_lua, &name);
    let wrapped = Val::Function(state.gc.alloc_closure(Closure::Rust(closure)));
    state.push(wrapped);
    Ok(1)
}

/// Resolve the public call frame without skipping user frames such as base `pcall`.
pub(crate) fn declared_lua_callsite_frame(state: &LuaState, lua_frame: usize) -> usize {
    let caller = lua_frame.saturating_sub(1);
    if wrapped_lua_key(state, caller).is_some() {
        caller
    } else {
        lua_frame
    }
}

fn wrapped_lua_key(state: &LuaState, frame: usize) -> Option<&str> {
    let function = state.stack_get(state.call_stack[frame].func);
    let Val::Function(reference) = function else {
        return None;
    };
    let closure = state.gc.closures.get(reference)?;
    let Closure::Rust(closure) = closure else {
        return None;
    };
    closure.name.strip_prefix(FORWARDER_NAME_PREFIX)
}

fn wrapped_lua_original(state: &mut LuaState) -> Val {
    let Some(key) = wrapped_lua_key(state, state.ci).map(str::to_owned) else {
        return Val::Nil;
    };
    let originals = registry_get(state, ORIGINALS_KEY);
    table_get(state, originals, &key)
}

fn forward_to_lua(state: &mut LuaState) -> LuaResult<u32> {
    let original = wrapped_lua_original(state);
    if !matches!(original, Val::Function(_)) {
        return Err(rilua::runtime_error(
            "declared Lua API wrapper lost its original function",
        ));
    }
    let arguments: Vec<Val> = (state.base..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let results = crate::lua_api::methods::call_function_state_multi(state, original, &arguments)?;
    let count = results.len() as u32;
    for value in results {
        state.push(value);
    }
    Ok(count)
}
