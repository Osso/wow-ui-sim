//! Private loader helpers for XML script binding slots.
//!
//! These are not WoW API globals. The XML loader emits calls to them when it
//! needs to install intrinsic script bindings without going through the public
//! `SetScript` normal-binding path.

use crate::lua_api::methods::{call_function_state, frame_id_from_stack, val_to_string};
use crate::lua_api::script_helpers::{ScriptBinding, remove_script_binding, set_script_binding};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub const SET_SCRIPT_BINDING_GLOBAL: &str = "__wow_uisim_set_script_binding";

/// W13: compiles `return function(<args>) <body> end` in the caller's
/// environment, protected-calls it once (discarding extra results) and
/// returns the first result. Errors are reported, never propagated.
pub const EVALUATE_SCRIPT_GLOBAL: &str = "__wow_uisim_evaluate_xml_wrapper";

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, SET_SCRIPT_BINDING_GLOBAL, set_script_binding_global)?;
    if crate::loader::helpers::uses_native_xml_wrapper_text() {
        LuaApiMut::register_function(lua, EVALUATE_SCRIPT_GLOBAL, evaluate_xml_wrapper_global)?;
    }
    Ok(())
}

fn evaluate_xml_wrapper_global(state: &mut LuaState) -> LuaResult<u32> {
    let source = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("XML script source expected"))?;
    let result = compile_wrapper(state, &source)
        .and_then(|loader| call_function_state(state, Val::Function(loader.gc_ref()), &[]));
    let handler = match result {
        Ok(handler) => handler,
        Err(error) => {
            crate::lua_api::script_helpers::call_error_handler_state(state, &error.to_string());
            Val::Nil
        }
    };
    state.push(handler);
    Ok(1)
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

fn compile_wrapper(state: &mut LuaState, source: &str) -> LuaResult<rilua::Function> {
    let env = current_function_env(state)
        .ok_or_else(|| runtime_error("XML wrapper requires a loader environment"))?;
    let loader = state.load(source)?;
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
