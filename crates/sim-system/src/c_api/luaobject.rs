//! Shared userdata protocol for modeled Lua object types.
//!
//! Every modeled object is a full userdata with per-instance public fields,
//! shared native method wrappers, hidden metatables, and uniform read-only
//! method/metamethod assignment errors.

use crate::lua_api::methods::call_function_state_multi;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::registry_set;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_bridge::stack_val;
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::vm::value::Userdata;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::luaobject::TYPES_KEY;
pub(crate) use sim_base::c_api::luaobject::allocate_object;
use sim_base::c_api::luaobject::current_rust_upvalue;
pub(crate) use sim_base::c_api::luaobject::object_env;
pub(crate) use sim_base::c_api::luaobject::prepare_type;
use sim_base::c_api::luaobject::raw_table_get;
pub(crate) use sim_base::c_api::luaobject::rust_closure;

const HELPER_KEY: &str = "__wow_luaobject";

pub fn register_runtime(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    if matches!(registry_get(state, HELPER_KEY), Val::Table(_)) {
        return Ok(());
    }
    registry_table_or_create(state, TYPES_KEY);
    let helper = create_table(state);
    registry_set(state, HELPER_KEY, helper);
    let Val::Table(helper_ref) = helper else {
        unreachable!()
    };
    crate::lua_bridge::table_set_rust_fn_static(state, helper_ref, "wrap_method", wrap_method)?;
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        helper_ref,
        "shared_format_number",
        shared_format_number,
    )?;
    for (name, function) in [
        ("new_instance", new_instance as rilua::RustFn),
        ("field_get", field_get),
        ("field_set", field_set),
    ] {
        crate::lua_bridge::table_set_rust_fn_static(state, helper_ref, name, function)?;
    }
    lua.exec(MAKE_TYPE_LUA)?;
    Ok(())
}

fn shared_format_number(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::c_api::numeric_formatter::shared_format_number(state);
    state.push(value);
    Ok(1)
}

const MAKE_TYPE_LUA: &str = r#"
local luaobject = debug.getregistry().__wow_luaobject
local metamethods = {
  __eq = true,
  __gc = true,
  __index = true,
  __metatable = true,
  __newindex = true,
  __tostring = true,
}
luaobject.metamethods = metamethods

function luaobject.build_public(ty, methods, shared)
  local public = {}
  for name, fn in pairs(methods) do
    if shared and shared[name] ~= nil then
      public[name] = shared[name]
    else
      public[name] = luaobject.wrap_method(fn, ty .. "." .. name)
    end
  end
  if shared then
    for name, fn in pairs(shared) do public[name] = fn end
  end
  return public
end

function luaobject.install_index(mt, public, lookup)
  mt.__index = function(object, key)
    local method = public[key]
    if method ~= nil then return method end
    if lookup then
      local value = lookup(object, key)
      if value ~= nil then return value end
    end
    return luaobject.field_get(object, key)
  end
end

function luaobject.install_newindex(mt, public, metamethods, store)
  mt.__newindex = function(object, key, value)
    if public[key] ~= nil or metamethods[key] then
      error("Attempted to assign to read-only key " .. tostring(key), 2)
    end
    if store and store(object, key, value) then return end
    luaobject.field_set(object, key, value)
  end
end

function luaobject.install_tostring(mt, ty, ids)
  mt.__tostring = function(object)
    return ty .. ": 0x" .. string.format("%x", ids[object] or 0)
  end
  mt.__wow_luaobject_type = ty
  mt.__metatable = false
end

function luaobject.make_type(ty, methods, shared, options)
  local public = luaobject.build_public(ty, methods, shared)
  local ids = setmetatable({}, {__mode='k'})
  local nextId = 0
  local proto = newproxy(true)
  local mt = getmetatable(proto)
  local lookup = options and options.lookup
  local store = options and options.store
  luaobject.install_index(mt, public, lookup)
  luaobject.install_newindex(mt, public, metamethods, store)
  luaobject.install_tostring(mt, ty, ids)
  return {
    new = function()
      local object = luaobject.new_instance(proto)
      nextId = nextId + 1
      ids[object] = nextId
      return object
    end,
    methods = public,
  }
end
"#;

fn wrap_method(state: &mut LuaState) -> LuaResult<u32> {
    let original = stack_val(state, 1);
    if !matches!(original, Val::Function(_)) {
        return Err(runtime_error("luaobject method must be a function"));
    }
    let wrapper = rust_closure(
        state,
        call_original_method,
        "luaobject.method",
        vec![original],
    );
    state.push(wrapper);
    Ok(1)
}

fn call_original_method(state: &mut LuaState) -> LuaResult<u32> {
    let original = current_rust_upvalue(state, 0)?;
    let args: Vec<Val> = (state.base..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let results = call_function_state_multi(state, original, &args)?;
    for value in &results {
        state.push(*value);
    }
    Ok(results.len() as u32)
}

fn new_instance(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error("luaobject prototype must be userdata"));
    };
    let Some(metatable) = state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.metatable())
    else {
        return Err(runtime_error("luaobject prototype has no metatable"));
    };
    let env = create_table(state);
    let Val::Table(env_ref) = env else {
        unreachable!()
    };
    let mut object = Userdata::with_metatable(Box::new(()), metatable);
    object.set_env(Some(env_ref));
    let instance = state.gc.alloc_userdata(object);
    state.push(Val::Userdata(instance));
    Ok(1)
}

fn field_get(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let key = stack_val(state, 2);
    let value = object_env(state, object)
        .map(|env| raw_table_get(state, env, key))
        .unwrap_or(Val::Nil);
    state.push(value);
    Ok(1)
}

fn field_set(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let key = stack_val(state, 2);
    let value = stack_val(state, 3);
    let env = object_env(state, object).ok_or_else(|| runtime_error("missing luaobject fields"))?;
    if let Some(table) = state.gc.tables.get_mut(env) {
        table.raw_set(key, value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(env);
    Ok(0)
}
