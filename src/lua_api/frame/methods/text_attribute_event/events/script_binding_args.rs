use crate::lua_api::frame::methods::forbidden_aspects::hook_component_allowed;
use crate::lua_api::methods::{call_function_state, val_to_string};
use crate::lua_api::script_helpers::{
    ScriptBinding, call_script_hook_protected, current_rust_args, get_script_taint,
    is_layout_script_handler, new_rust_script_closure, rust_closure_upvalues,
    set_script_binding_with_taint,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn optional_script_binding_from_stack(
    state: &mut LuaState,
    index: i32,
) -> LuaResult<ScriptBinding> {
    match stack_val(state, index) {
        Val::Nil => Ok(ScriptBinding::Normal),
        Val::Num(raw) if raw.is_finite() => parse_script_binding(raw),
        other => Err(runtime_error(format!(
            "script binding type must be a number, got {}",
            other.type_name()
        ))),
    }
}

fn parse_script_binding(raw: f64) -> LuaResult<ScriptBinding> {
    let binding_index = raw as i32;
    if binding_index as f64 == raw
        && let Some(binding) = ScriptBinding::from_index(binding_index)
    {
        return Ok(binding);
    }
    Err(runtime_error(format!(
        "script binding type must be 0, 1, or 2, got {raw}"
    )))
}

/// Replace an existing script by a composite that also runs `hook`.
///
/// VERIFIED (request 80, Q2; PTR and Mists too): the entry keeps the source of
/// the original script, and the composite keeps the source of the hooker.
pub(super) fn chain_hooked_script(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
    old: Val,
    hook: Val,
) {
    let source = get_script_taint(state, frame_id, handler_name, ScriptBinding::Normal);
    let composite = build_hooked_script(state, frame_id, handler_name, old, hook);
    set_script_binding_with_taint(
        state,
        frame_id,
        handler_name,
        ScriptBinding::Normal,
        composite,
        source.as_deref(),
    );
}

/// VERIFIED (F5; request 80, Q2): each level calls the previous handler unprotected then
/// its own hook protected. The forbidden-aspect gate applies per component.
fn build_hooked_script(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
    old: Val,
    hook: Val,
) -> Val {
    let hooker = crate::lua_api::taint::current_stack_taint(state).map_or(Val::Nil, |taint| {
        Val::Str(state.gc.intern_string(taint.as_bytes()))
    });
    let upvalues = vec![
        old,
        hook,
        Val::Num(frame_id as f64),
        Val::Bool(is_layout_script_handler(handler_name)),
        hooker,
    ];
    new_rust_script_closure(state, call_hooked_script, "HookScriptComposite", upvalues)
}

fn call_hooked_script(state: &mut LuaState) -> LuaResult<u32> {
    let upvalues = rust_closure_upvalues(state)?;
    let (old, hook) = (upvalues[0], upvalues[1]);
    let Val::Num(frame_id) = upvalues[2] else {
        return Err(runtime_error("HookScript composite lost its frame id"));
    };
    let layout = matches!(upvalues[3], Val::Bool(true));
    let args = current_rust_args(state);
    if hook_component_allowed(state, frame_id as u64, layout, old)? {
        call_function_state(state, old, &args)?;
    }
    if hook_component_allowed(state, frame_id as u64, layout, hook)? {
        let hooker = val_to_string(state, upvalues[4]).map(Into::into);
        call_script_hook_protected(state, hook, hooker, &args);
    }
    Ok(0)
}

pub(super) fn reject_unsupported_hook_binding(
    state: &mut LuaState,
    binding: ScriptBinding,
) -> bool {
    if binding == ScriptBinding::Normal {
        return false;
    }
    state.push(Val::Bool(false));
    true
}
