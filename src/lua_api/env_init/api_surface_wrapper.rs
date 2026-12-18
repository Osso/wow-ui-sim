//! Wrap undeclared C compatibility functions as Lua closures for the product
//! API surface represented by wowless. Declared API functions stay Rust C
//! closures; temporary compatibility globals remain callable through wrappers.

use crate::lua_bridge::{FromStack, stack_val};
use rilua::LuaApiMut;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const SOURCE: &str = include_str!("api_surface_wrapper.lua");

pub(super) fn wrap_undeclared_c_functions(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "__wow_api_declared", declared)?;
    LuaApiMut::register_function(lua, "__wow_api_namespaces", namespaces)?;
    LuaApiMut::register_function(lua, "__wow_wrap_declared_lua", wrap_declared_lua)?;
    let wrapper = lua.load_bytes(SOURCE.as_bytes(), "@api_surface_wrapper.lua")?;
    lua.call_function(&wrapper, &[])?;
    LuaApiMut::set_global_val(lua, "__wow_api_declared", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_api_namespaces", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__wow_wrap_declared_lua", Val::Nil)?;
    Ok(())
}

fn declared(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    state.push(Val::Bool(sim_data_profile::api_profile::contains(&name)));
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

fn wrap_declared_lua(state: &mut LuaState) -> LuaResult<u32> {
    let function = stack_val(state, 1);
    let mut closure = RustClosure::new(forward_to_lua, "declared_lua_api");
    closure.upvalues = vec![function];
    let wrapped = Val::Function(state.gc.alloc_closure(Closure::Rust(closure)));
    state.push(wrapped);
    Ok(1)
}

fn forward_to_lua(state: &mut LuaState) -> LuaResult<u32> {
    let function = state.stack_get(state.call_stack[state.ci].func);
    let original = match function {
        Val::Function(reference) => state.gc.closures.get(reference).and_then(|closure| {
            if let Closure::Rust(closure) = closure {
                closure.upvalues.first().copied()
            } else {
                None
            }
        }),
        _ => None,
    };
    let Some(original) = original else {
        return Ok(0);
    };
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
