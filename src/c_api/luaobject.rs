//! Shared userdata protocol for modeled Lua object types.
//!
//! Every modeled object is a full userdata with per-instance public fields,
//! shared native method wrappers, hidden metatables, and uniform read-only
//! method/metamethod assignment errors.

use crate::lua_api::methods::{
    call_function_state_multi, create_string, create_table, registry_get, registry_set,
    registry_table_or_create, table_set, table_set_num, val_to_string,
};
use crate::lua_bridge::stack_val;
use rilua::LuaApiMut;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::vm::value::Userdata;
use rilua::{LuaResult, Val, runtime_error};
use std::any::Any;

const HELPER_KEY: &str = "__wow_luaobject";
const TYPES_KEY: &str = "__wow_luaobject_types";

pub(crate) struct PreparedType {
    #[cfg(feature = "timed-signal-maps")]
    pub(crate) metatable: rilua::vm::gc::arena::GcRef<Table>,
    pub(crate) methods: rilua::vm::gc::arena::GcRef<Table>,
}

pub(crate) fn register_runtime(lua: &mut rilua::Lua) -> crate::Result<()> {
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

pub(crate) fn rust_closure(
    state: &mut LuaState,
    func: rilua::RustFn,
    name: &'static str,
    upvalues: Vec<Val>,
) -> Val {
    let mut closure = RustClosure::new(func, name);
    closure.upvalues = upvalues;
    Val::Function(state.gc.alloc_closure(Closure::Rust(closure)))
}

fn current_rust_upvalue(state: &mut LuaState, index: usize) -> LuaResult<Val> {
    let Val::Function(reference) = state.stack_get(state.call_stack[state.ci].func) else {
        return Err(runtime_error("missing luaobject handler closure"));
    };
    let Some(Closure::Rust(closures)) = state.gc.closures.get(reference) else {
        return Err(runtime_error("invalid luaobject handler closure"));
    };
    closures
        .upvalues
        .get(index)
        .copied()
        .ok_or_else(|| runtime_error("missing luaobject handler upvalue"))
}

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

fn type_cache_entry(state: &mut LuaState, type_name: &str) -> LuaResult<Option<(Val, Val)>> {
    let cache = registry_table_or_create(state, TYPES_KEY);
    let Val::Table(cache_ref) = cache else {
        unreachable!()
    };
    let key = create_string(state, type_name);
    let entry = state
        .gc
        .tables
        .get(cache_ref)
        .map(|table| table.get(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    let Val::Table(entry_ref) = entry else {
        return Ok(None);
    };
    let table = state.gc.tables.get(entry_ref);
    let Some(table) = table else {
        return Ok(None);
    };
    let metatable = table.get_int(1);
    let methods = table.get_int(2);
    if !matches!(metatable, Val::Table(_)) || !matches!(methods, Val::Table(_)) {
        return Ok(None);
    }
    Ok(Some((metatable, methods)))
}

pub(crate) fn is_type(state: &mut LuaState, value: Val, type_name: &str) -> bool {
    let Val::Userdata(reference) = value else {
        return false;
    };
    let Some(metatable) = state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.metatable())
    else {
        return false;
    };
    let key = create_string(state, "__wow_luaobject_type");
    let marker = raw_table_get(state, metatable, key);
    let Val::Str(string_ref) = marker else {
        return false;
    };
    state
        .gc
        .string_arena
        .get(string_ref)
        .is_some_and(|string| string.data() == type_name.as_bytes())
}

fn install_mt_index_newindex(state: &mut LuaState, mt: Val, methods_value: Val) -> LuaResult<()> {
    let index = rust_closure(
        state,
        luaobject_index,
        "luaobject.index",
        vec![methods_value],
    );
    let newindex = rust_closure(
        state,
        luaobject_newindex,
        "luaobject.newindex",
        vec![methods_value],
    );
    table_set(state, mt, "__index", index);
    table_set(state, mt, "__newindex", newindex);
    Ok(())
}

fn install_mt_tostring(state: &mut LuaState, mt: Val, type_name: &str) -> LuaResult<()> {
    let type_name_value = create_string(state, type_name);
    let tostring = rust_closure(
        state,
        luaobject_tostring,
        "luaobject.tostring",
        vec![type_name_value],
    );
    table_set(state, mt, "__tostring", tostring);
    table_set(state, mt, "__wow_luaobject_type", type_name_value);
    table_set(state, mt, "__metatable", Val::Bool(false));
    Ok(())
}

fn install_type_metatable(
    state: &mut LuaState,
    metatable: rilua::vm::gc::arena::GcRef<Table>,
    methods: rilua::vm::gc::arena::GcRef<Table>,
    type_name: &str,
) -> LuaResult<()> {
    let mt = Val::Table(metatable);
    let methods_value = Val::Table(methods);
    install_mt_index_newindex(state, mt, methods_value)?;
    install_mt_tostring(state, mt, type_name)?;
    Ok(())
}

fn cache_prepared_type(
    state: &mut LuaState,
    type_name: &str,
    metatable: rilua::vm::gc::arena::GcRef<Table>,
    methods: rilua::vm::gc::arena::GcRef<Table>,
) -> LuaResult<()> {
    let entry = create_table(state);
    let Val::Table(entry_ref) = entry else {
        unreachable!()
    };
    table_set_num(state, entry_ref, 1.0, Val::Table(metatable));
    table_set_num(state, entry_ref, 2.0, Val::Table(methods));
    let cache = registry_table_or_create(state, TYPES_KEY);
    let key = create_string(state, type_name);
    if let Val::Table(cache_ref) = cache {
        if let Some(table) = state.gc.tables.get_mut(cache_ref) {
            table.raw_set(key, entry, &state.gc.string_arena)?;
        }
        state.gc.barrier_back(cache_ref);
    }
    Ok(())
}

pub(crate) fn prepare_type(
    state: &mut LuaState,
    type_name: &str,
) -> LuaResult<Option<PreparedType>> {
    if type_cache_entry(state, type_name)?.is_some() {
        return Ok(None);
    }
    let metatable = state.gc.alloc_table(Table::new());
    let methods = state.gc.alloc_table(Table::new());
    install_type_metatable(state, metatable, methods, type_name)?;
    cache_prepared_type(state, type_name, metatable, methods)?;
    Ok(Some(PreparedType {
        #[cfg(feature = "timed-signal-maps")]
        metatable,
        methods,
    }))
}

pub(crate) fn allocate_object<T: Any>(
    state: &mut LuaState,
    type_name: &str,
    data: T,
) -> LuaResult<Val> {
    let Some((Val::Table(metatable), _)) = type_cache_entry(state, type_name)? else {
        return Err(runtime_error(format!(
            "luaobject type {type_name} is not initialized"
        )));
    };
    let env = create_table(state);
    let Val::Table(env_ref) = env else {
        unreachable!()
    };
    let mut userdata = Userdata::with_metatable(Box::new(data), metatable);
    userdata.set_env(Some(env_ref));
    let reference = state.gc.alloc_userdata(userdata);
    Ok(Val::Userdata(reference))
}

pub(crate) fn object_env(
    state: &LuaState,
    object: Val,
) -> Option<rilua::vm::gc::arena::GcRef<Table>> {
    let Val::Userdata(reference) = object else {
        return None;
    };
    state.gc.userdata.get(reference)?.env()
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

fn raw_table_get(state: &LuaState, table: rilua::vm::gc::arena::GcRef<Table>, key: Val) -> Val {
    state
        .gc
        .tables
        .get(table)
        .map(|table| table.get(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn readonly_metamethod(state: &LuaState, key: Val) -> bool {
    let Val::Str(reference) = key else {
        return false;
    };
    let Some(lua_string) = state.gc.string_arena.get(reference) else {
        return false;
    };
    matches!(
        lua_string.data(),
        b"__eq" | b"__gc" | b"__index" | b"__metatable" | b"__newindex" | b"__tostring"
    )
}

fn luaobject_index(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let key = stack_val(state, 2);
    let Some(env) = object_env(state, object) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let methods = current_rust_upvalue(state, 0)?;
    let Val::Table(methods_ref) = methods else {
        return Err(runtime_error("invalid luaobject methods table"));
    };
    let method = raw_table_get(state, methods_ref, key);
    if method != Val::Nil {
        state.push(method);
        return Ok(1);
    }
    let value = raw_table_get(state, env, key);
    state.push(value);
    Ok(1)
}

fn luaobject_newindex(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let key = stack_val(state, 2);
    let value = stack_val(state, 3);
    let methods = current_rust_upvalue(state, 0)?;
    let Val::Table(methods_ref) = methods else {
        return Err(runtime_error("invalid luaobject methods table"));
    };
    if raw_table_get(state, methods_ref, key) != Val::Nil || readonly_metamethod(state, key) {
        let rendered = val_to_string(state, key).unwrap_or_else(|| key.type_name().to_owned());
        return Err(runtime_error(format!(
            "Attempted to assign to read-only key {rendered}"
        )));
    }
    let env = object_env(state, object).ok_or_else(|| runtime_error("missing luaobject fields"))?;
    if let Some(table) = state.gc.tables.get_mut(env) {
        table.raw_set(key, value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(env);
    Ok(0)
}

fn luaobject_tostring(state: &mut LuaState) -> LuaResult<u32> {
    let type_value = current_rust_upvalue(state, 0)?;
    let type_name = val_to_string(state, type_value).unwrap_or_else(|| "userdata".to_owned());
    let index = match stack_val(state, 1) {
        Val::Userdata(reference) => reference.index(),
        _ => 0,
    };
    let text = format!("{type_name}: 0x{index:x}");
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}
