use crate::lua_api::methods::{
    frame_id_from_stack, registry_set, registry_table_or_create, table_get, table_set,
    val_to_string,
};
use crate::lua_api::script_helpers::{ScriptBinding, remove_script_binding, set_script_binding};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};

/// W13: compiles `return function(<args>) <body> end` in the caller's
/// environment, protected-calls it once (discarding extra results) and
/// returns the first result. Errors are reported, never propagated.
/// Held in the registry, not published as a global. Generated chunks must
/// never look it up by name (their scoped fenv has only `unpack`, so
/// `debug.getregistry()` fails); host chunks receive it as a local
/// argument from Rust instead. See `EVALUATE_SCRIPT_LOCAL` in
/// `loader::helpers`. Not registered on profiles without the native wrapper.
pub const EVALUATE_SCRIPT_REGISTRY_KEY: &str = "__wow_uisim_evaluate_xml_wrapper";

pub const ACCEPT_SCRIPT_REGISTRY_KEY: &str = "__wow_uisim_accept_xml_script";
pub const SET_SCRIPT_BINDING_REGISTRY_KEY: &str = "__wow_uisim_set_script_binding";
pub const XML_GLOBAL_REGISTRY_KEY: &str = "__wow_uisim_xml_global";
pub const XML_STORE_REGISTRY_KEY: &str = "__wow_uisim_xml_store";
pub const XML_MIXIN_REGISTRY_KEY: &str = "__wow_uisim_xml_mixin";
pub const XML_MISSING_TEMPLATE_REGISTRY_KEY: &str = "__wow_uisim_xml_missing_template";
pub const XML_ANIMATION_GROUP_REGISTRY_KEY: &str = "__wow_uisim_xml_animation_group";

/// Creates a helper of the generated chunks. The registry keeps it alive.
pub fn register_private(state: &mut LuaState, key: &'static str, function: RustFn) -> Val {
    let closure = rilua::vm::closure::RustClosure::new(function, key);
    let helper = Val::Function(
        state
            .gc
            .alloc_closure(rilua::vm::closure::Closure::Rust(closure)),
    );
    registry_set(state, key, helper);
    helper
}

/// The value of a `KeyValue` with `type="global"`.
pub fn xml_global(state: &mut LuaState) -> LuaResult<u32> {
    let path = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("XML global name expected"))?;
    let value = super::create_frame::resolve_xml_global(state, &path);
    state.push(value);
    Ok(1)
}

/// The store of a `KeyValue` into a region or an animation object: no `__newindex` runs.
pub fn xml_store(state: &mut LuaState) -> LuaResult<u32> {
    let [object, key, value] = [1, 2, 3].map(|index| stack_val(state, index));
    rilua::api::rawset_for_caller(state, object, key, value)?;
    Ok(0)
}

/// The `mixin` of a region or an animation object. A name without a table does nothing.
pub fn xml_mixin(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let name = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("XML mixin name expected"))?;
    // With a third argument the caller has looked the name up already, without a table.
    let mixin = match stack_val(state, 3) {
        Val::Nil => super::create_frame::resolve_xml_global(state, &name),
        _ => Val::Nil,
    };
    if matches!(mixin, Val::Table(_)) {
        super::real::mixins::apply_mixin(state, object, mixin)?;
    } else if let Some(id) = crate::lua_api::methods::extract_frame_id(state, object) {
        super::create_frame::warn_bad_mixin(state, id, &name);
    }
    Ok(0)
}

/// The warning about an inherited name without a template. The load continues.
pub fn xml_missing_template(state: &mut LuaState) -> LuaResult<u32> {
    let name = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("XML template name expected"))?;
    let message = format!("Couldn't find inherited node: {name}");
    crate::lua_api::warnings::queue_operation_warning_state(state, message);
    Ok(0)
}

pub fn evaluate_xml_wrapper_global(state: &mut LuaState) -> LuaResult<u32> {
    let target = stack_val(state, 1);
    let source = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("XML script source expected"))?;
    let chunk_name = val_to_string(state, stack_val(state, 3))
        .unwrap_or_else(|| "*UnknownFile:0_Xml".to_string());
    let declaration = numeric_stack_u64(state, 4);
    let env = current_function_env_info(state)
        .ok_or_else(|| runtime_error("XML wrapper requires a loader environment"))?;
    let handler = if declaration == 0 {
        load_xml_handler(state, &source, &chunk_name, &env.table, None)
    } else {
        let taint = crate::lua_api::taint::current_stack_taint(state);
        let key = format!("{}:{declaration}:{taint:?}", env.identity);
        load_cached_xml_handler(state, target, &source, &chunk_name, &env.table, &key)?
    };
    state.push(handler);
    Ok(1)
}

fn load_cached_xml_handler(
    state: &mut LuaState,
    target: Val,
    source: &str,
    chunk_name: &str,
    env: &rilua::Table,
    key: &str,
) -> LuaResult<Val> {
    let cache = registry_table_or_create(state, "__wow_xml_wrapper_cache");
    match table_get(state, cache, key) {
        handler @ Val::Function(_) => return Ok(handler),
        Val::Bool(false) => {
            queue_reuse_warning(state, target);
            return Ok(Val::Nil);
        }
        _ => {}
    }
    Ok(load_xml_handler(
        state,
        source,
        chunk_name,
        env,
        Some((cache, key)),
    ))
}

fn load_xml_handler(
    state: &mut LuaState,
    source: &str,
    chunk_name: &str,
    env: &rilua::Table,
    cache: Option<(Val, &str)>,
) -> Val {
    match compile_xml_wrapper(state, source, chunk_name, env) {
        Ok(loader) => {
            let handler = execute_xml_wrapper(state, loader);
            if let Some((table, key)) = cache
                && matches!(handler, Val::Function(_))
            {
                table_set(state, table, key, handler);
            }
            handler
        }
        Err(message) => {
            if let Some((table, key)) = cache {
                table_set(state, table, key, Val::Bool(false));
            }
            report_xml_wrapper_error(state, &message);
            Val::Nil
        }
    }
}

fn numeric_stack_u64(state: &mut LuaState, index: i32) -> u64 {
    match stack_val(state, index) {
        Val::Num(value) if value.is_finite() && value >= 0.0 => value as u64,
        _ => 0,
    }
}

fn queue_reuse_warning(state: &mut LuaState, target: Val) {
    let (object_type, debug_name) = script_object_label(state, target);
    crate::lua_api::warnings::queue_operation_warning_state(
        state,
        format!(
            "{object_type} {debug_name}: Attempt to reuse function 0 with different environment"
        ),
    );
}

fn report_xml_wrapper_error(state: &mut LuaState, message: &str) {
    crate::lua_api::script_helpers::call_error_handler_state(state, message);
    crate::lua_api::warnings::queue_operation_warning_state(state, message.to_string());
}

fn script_object_label(state: &mut LuaState, target: Val) -> (String, String) {
    let frame_id = crate::lua_api::methods::extract_frame_id(state, target);
    let Some(frame_id) = frame_id else {
        return ("Frame".to_string(), "Unknown".to_string());
    };
    let sim = crate::lua_api::methods::borrow_state(state).expect("state is available");
    let Some(frame) = sim.widgets.get(frame_id) else {
        return ("Frame".to_string(), "Unknown".to_string());
    };
    let object_type = if frame.widget_type == crate::widget::WidgetType::WorldFrame {
        "Frame".to_string()
    } else {
        frame
            .object_type_name
            .clone()
            .unwrap_or_else(|| frame.widget_type.as_str().to_string())
    };
    let debug_name = frame
        .name
        .clone()
        .unwrap_or_else(|| format!("{}:{frame_id}", frame.widget_type.as_str()));
    (object_type, debug_name)
}

struct CallerEnv {
    table: rilua::Table,
    identity: u64,
}

/// Protected compile, then call. Compilation failures are cached by the caller.
fn compile_xml_wrapper(
    state: &mut LuaState,
    source: &str,
    chunk_name: &str,
    env: &rilua::Table,
) -> Result<rilua::Function, String> {
    let loader = LuaApiMut::load_bytes(state, source.as_bytes(), chunk_name)
        .map_err(crate::lua_errors::format_lua_error)?;
    rilua::api::state_set_fenv(state, &loader, env).map_err(|error| error.to_string())?;
    Ok(loader)
}

fn execute_xml_wrapper(state: &mut LuaState, loader: rilua::Function) -> Val {
    match crate::lua_api::script_helpers::protected_call_state(
        state,
        Val::Function(loader.gc_ref()),
        &[],
    ) {
        Ok(results) => results.into_iter().next().unwrap_or(Val::Nil),
        Err(error) => {
            let message =
                val_to_string(state, error).unwrap_or_else(|| "XML wrapper failed".to_string());
            report_xml_wrapper_error(state, &message);
            Val::Nil
        }
    }
}

/// Environment of the nearest Lua caller (the generated XML chunk), so
/// the compiled wrapper sees the same globals as inline generated code.
fn current_function_env_info(state: &mut LuaState) -> Option<CallerEnv> {
    state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| {
            let Val::Function(function) = state.stack_get(frame.func) else {
                return None;
            };
            match state.gc.closures.get(function) {
                Some(rilua::vm::closure::Closure::Lua(closure)) => {
                    let identity =
                        ((closure.env.generation() as u64) << 32) | closure.env.index() as u64;
                    Some(CallerEnv {
                        table: rilua::Table::from_gc_ref(closure.env),
                        identity,
                    })
                }
                _ => None,
            }
        })
}

pub fn set_script_binding_from_xml(state: &mut LuaState) -> LuaResult<u32> {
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
