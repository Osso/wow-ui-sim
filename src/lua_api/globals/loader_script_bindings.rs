//! Private loader helpers for XML script binding slots.
//!
//! These are not WoW API globals. The XML loader emits calls to them when it
//! needs to install intrinsic script bindings without going through the public
//! `SetScript` normal-binding path.

use crate::lua_api::methods::{
    frame_id_from_stack, registry_set, registry_table_or_create, table_get, table_set,
    val_to_string,
};
use crate::lua_api::script_helpers::{ScriptBinding, remove_script_binding, set_script_binding};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub const SET_SCRIPT_BINDING_GLOBAL: &str = "__wow_uisim_set_script_binding";

/// W13: compiles `return function(<args>) <body> end` in the caller's
/// environment, protected-calls it once (discarding extra results) and
/// returns the first result. Errors are reported, never propagated.
/// Held in the registry, not published as a global. Generated chunks must
/// never look it up by name (their scoped fenv has only `unpack`, so
/// `debug.getregistry()` fails); host chunks receive it as a local
/// argument from Rust instead. See `EVALUATE_SCRIPT_LOCAL`.
pub const EVALUATE_SCRIPT_REGISTRY_KEY: &str = "__wow_uisim_evaluate_xml_wrapper";

/// Local name under which host chunks receive the evaluate helper.
pub const EVALUATE_SCRIPT_LOCAL: &str = "__wow_evaluate_xml_wrapper";

/// The registry-held evaluate helper, for passing to host chunks as an
/// argument. Returns `Val::Nil` on profiles without the native wrapper.
pub(crate) fn evaluate_xml_wrapper_value(state: &mut LuaState) -> Val {
    crate::lua_api::methods::registry_get(state, EVALUATE_SCRIPT_REGISTRY_KEY)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, SET_SCRIPT_BINDING_GLOBAL, set_script_binding_global)?;
    if crate::loader::helpers::uses_native_xml_wrapper_text() {
        register_evaluate_xml_wrapper(lua)?;
    }
    Ok(())
}

fn register_evaluate_xml_wrapper(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let closure = rilua::vm::closure::Closure::Rust(rilua::vm::closure::RustClosure::new(
        evaluate_xml_wrapper_global,
        EVALUATE_SCRIPT_REGISTRY_KEY,
    ));
    let closure_ref = state.gc.alloc_closure(closure);
    registry_set(
        state,
        EVALUATE_SCRIPT_REGISTRY_KEY,
        Val::Function(closure_ref),
    );
    Ok(())
}

fn evaluate_xml_wrapper_global(state: &mut LuaState) -> LuaResult<u32> {
    let source = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("XML script source expected"))?;
    let chunk_name = val_to_string(state, stack_val(state, 2));
    let key = xml_wrapper_cache_key(state, chunk_name.as_deref(), &source);
    let cache = registry_table_or_create(state, "__wow_xml_wrapper_cache");
    let cached = table_get(state, cache, &key);
    if !matches!(cached, Val::Nil) {
        state.push(result_from_cached_xml_wrapper(cached));
        return Ok(1);
    }
    let handler = compile_xml_wrapper_handler(state, &source, chunk_name.as_deref());
    table_set(state, cache, &key, handler);
    state.push(result_from_cached_xml_wrapper(handler));
    Ok(1)
}

fn result_from_cached_xml_wrapper(handler: Val) -> Val {
    if matches!(handler, Val::Bool(_)) {
        Val::Nil
    } else {
        handler
    }
}

fn compile_xml_wrapper_handler(
    state: &mut LuaState,
    source: &str,
    chunk_name: Option<&str>,
) -> Val {
    match evaluate_wrapper(state, source, chunk_name) {
        Ok(results) => match results.into_iter().next().unwrap_or(Val::Nil) {
            handler @ Val::Function(_) => handler,
            _ => Val::Bool(false),
        },
        Err(error) => {
            crate::lua_api::script_helpers::call_error_handler_raw_state(state, &error);
            Val::Bool(false)
        }
    }
}

fn xml_wrapper_cache_key(state: &LuaState, chunk_name: Option<&str>, source: &str) -> String {
    let (environment, declaration) = current_function_cache_identity(state).unwrap_or_default();
    format!(
        "{environment}\u{1f}{declaration}\u{1f}{}\u{1f}{source}",
        chunk_name.unwrap_or("")
    )
}

fn current_function_cache_identity(state: &LuaState) -> Option<(String, String)> {
    state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| {
            let Val::Function(function) = state.stack_get(frame.func) else {
                return None;
            };
            let rilua::vm::closure::Closure::Lua(closure) = state.gc.closures.get(function)? else {
                return None;
            };
            let env = closure.env;
            let environment = format!("{}:{}", env.index(), env.generation());
            let proto = closure.proto.as_ref();
            let file = proto.source.split('\0').next().unwrap_or_default();
            let declaration = format!(
                "{}:{}:{file}:{}",
                function.index(),
                function.generation(),
                proto.line_defined
            );
            Some((environment, declaration))
        })
}

/// Protected compile+call. `protected_call_state` closes upvalues left
/// open by the failed call before the error handler runs, so a handler
/// reading a captured local (e.g. via `debug.traceback`) sees its value.
fn evaluate_wrapper(
    state: &mut LuaState,
    source: &str,
    chunk_name: Option<&str>,
) -> Result<Vec<Val>, String> {
    let loader =
        compile_wrapper(state, source, chunk_name).map_err(crate::lua_errors::format_lua_error)?;
    crate::lua_api::script_helpers::protected_call_state(state, Val::Function(loader.gc_ref()), &[])
        .map_err(|error| {
            val_to_string(state, error).unwrap_or_else(|| "XML wrapper failed".to_string())
        })
}

/// Environment of the nearest Lua caller (the generated XML chunk), so
/// the compiled wrapper sees the same globals as inline generated code.
fn current_function_env(state: &mut LuaState) -> Option<rilua::Table> {
    state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| {
            let Val::Function(function) = state.stack_get(frame.func) else {
                return None;
            };
            match state.gc.closures.get(function) {
                Some(rilua::vm::closure::Closure::Lua(closure)) => {
                    Some(rilua::Table::from_gc_ref(closure.env))
                }
                _ => None,
            }
        })
}

fn compile_wrapper(
    state: &mut LuaState,
    source: &str,
    chunk_name: Option<&str>,
) -> LuaResult<rilua::Function> {
    let env = current_function_env(state)
        .ok_or_else(|| runtime_error("XML wrapper requires a loader environment"))?;
    let loader =
        LuaApiMut::load_bytes(state, source.as_bytes(), chunk_name.unwrap_or("=(string)"))?;
    rilua::api::state_set_fenv(state, &loader, &env)?;
    Ok(loader)
}

fn set_script_binding_global(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let handler_name = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("set script binding: handler name required"))?;
    let binding = script_binding_from_stack(state, 3)?;
    let handler = stack_val(state, 4);

    match handler {
        Val::Nil => remove_script_binding(state, frame_id, &handler_name, binding),
        Val::Function(_) => set_script_binding(state, frame_id, &handler_name, binding, handler),
        other => {
            return Err(runtime_error(format!(
                "set script binding: handler must be a function or nil, got {}",
                other.type_name()
            )));
        }
    }
    Ok(0)
}

fn script_binding_from_stack(state: &mut LuaState, index: i32) -> LuaResult<ScriptBinding> {
    match stack_val(state, index) {
        Val::Num(raw) if raw.is_finite() => {
            let binding_index = raw as i32;
            if binding_index as f64 == raw
                && let Some(binding) = ScriptBinding::from_index(binding_index)
            {
                return Ok(binding);
            }
            Err(runtime_error(format!(
                "set script binding: binding must be 0, 1, or 2, got {raw}"
            )))
        }
        other => Err(runtime_error(format!(
            "set script binding: binding must be a number, got {}",
            other.type_name()
        ))),
    }
}
