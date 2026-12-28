//! Attribute, frame-flag, and script-flag RustFn methods.

use super::helpers::{attribute_to_val, store_simple_attribute, val_to_f32};
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_attribute_for, can_change_protected_state_for, lockdown_covers_frame,
};
use crate::lua_api::globals::real::protected_globals::refuse_tainted_secure_call;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, frame_id_from_stack,
    frame_ref, val_to_string,
};
use crate::lua_api::script_helpers::{
    ScriptBinding, ScriptDispatchHandler, call_error_handler_state, get_script_entry,
    protected_lua_pcall_state, run_script_entry,
};
use crate::lua_api::taint::runtime_error_with_taint;
use crate::lua_bridge::stack_val;
use crate::widget::attribute_key;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaError, LuaResult, Val};

pub(super) fn get_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let keys = build_attribute_keys(state)?;
    let attr = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|frame| {
            keys.iter()
                .find_map(|key| frame.attributes.get(key.as_str()).cloned())
        })
    };
    let val = attribute_to_val(state, attr.as_ref());
    state.push(val);
    Ok(1)
}

const ATTRIBUTE_NAME_USAGE: &str = "Arguments: (\"name\")";

/// Clean-room 426: only the name selects the form. The prefix and the suffix are not tested.
fn build_attribute_keys(state: &LuaState) -> LuaResult<Vec<String>> {
    let first = stack_val(state, 2);
    let name = stack_val(state, 3);
    let arg_count = state.top.saturating_sub(state.base);
    if arg_count == 4 && is_attribute_name(name) {
        let affix = |value| attribute_text(state, value).unwrap_or_default();
        let (prefix, suffix) = (affix(first), affix(stack_val(state, 4)));
        return Ok(attribute_text(state, name)
            .map(|name| attribute_lookup_keys(&prefix, &name, &suffix))
            .unwrap_or_default());
    }
    if !is_attribute_name(first) {
        return Err(runtime_error_with_taint(state, ATTRIBUTE_NAME_USAGE));
    }
    Ok(attribute_text(state, first).into_iter().collect())
}

fn is_attribute_name(value: Val) -> bool {
    matches!(value, Val::Str(_) | Val::Num(_))
}

/// `None` for other types, and for a string that is not UTF-8.
fn attribute_text(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Num(_) => Some(value.to_string()),
        _ => val_to_string(state, value),
    }
}

fn attribute_lookup_keys(prefix: &str, name: &str, suffix: &str) -> Vec<String> {
    let mut keys = Vec::with_capacity(5);
    keys.push(format!("{prefix}{name}{suffix}"));
    keys.push(format!("*{name}{suffix}"));
    keys.push(format!("{prefix}{name}*"));
    keys.push(format!("*{name}*"));
    keys.push(name.to_string());
    keys
}

const ATTRIBUTE_WRITE_USAGE: &str = "Arguments: (\"name\", value)";
const ATTRIBUTE_EXECUTE_USAGE: &str = "Arguments: (\"name\" [, ...])";
const ATTRIBUTE_CLEAR_USAGE: &str = "Usage: local cleared = self:ClearAttribute(attributeName)";

/// The first argument as an attribute name (clean-room 430, 431). `None` for a string that is not
/// UTF-8.
fn attribute_name_argument(
    state: &LuaState,
    bad_name: impl FnOnce(&LuaState) -> LuaError,
) -> LuaResult<Option<String>> {
    let name = stack_val(state, 2);
    if !is_attribute_name(name) {
        return Err(bad_name(state));
    }
    Ok(attribute_text(state, name))
}

/// The frame and the name of a permitted write. A refused caller gets no argument error
/// (clean-room 431).
fn attribute_write_target(state: &mut LuaState) -> LuaResult<Option<(u64, String)>> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_attribute_for(state, id) {
        return Ok(None);
    }
    let name = attribute_name_argument(state, |state| {
        runtime_error_with_taint(state, ATTRIBUTE_WRITE_USAGE)
    })?;
    Ok(name.map(|name| (id, name)))
}

/// An absent value is nil. The handler runs after the write, also for an equal value. It gets the
/// name of this call in lower case, not the stored one (clean-room 430, 431).
pub(super) fn set_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 3);
    let Some((id, name)) = attribute_write_target(state)? else {
        return Ok(0);
    };
    store_simple_attribute(state, id, &name, value)?;
    let name = create_string(state, &attribute_key(&name));
    let frame = frame_ref(state, id)?;
    let entry = get_script_entry(state, id, "OnAttributeChanged", ScriptBinding::Normal);
    if let Some(entry) = entry {
        dispatch_attribute_changed(state, &entry, frame, name, value);
    } else {
        dispatch_direct_attribute_changed(state, frame, name, value);
    }
    Ok(0)
}

pub(super) fn dispatch_attribute_changed(
    state: &mut LuaState,
    entry: &ScriptDispatchHandler,
    frame: Val,
    name: Val,
    value: Val,
) {
    let Ok(dispatcher) = crate::lua_api::script_helpers::load_constant_factory(
        state,
        r#"
        local handler, frame, name, value = ...
        handler(frame, name, value)
        "#,
        "=(string)",
    ) else {
        return;
    };
    let call_result = run_script_entry(state, entry, &[frame, name, value], |state, handler, _| {
        protected_lua_pcall_state(
            state,
            Val::Function(dispatcher.gc_ref()),
            &[handler, frame, name, value],
        )
    });
    if let Err(error) = call_result {
        call_error_handler_state(state, &error);
    }
}

fn dispatch_direct_attribute_changed(state: &mut LuaState, frame: Val, name: Val, value: Val) {
    let Ok(dispatcher) = crate::lua_api::script_helpers::load_constant_factory(
        state,
        r#"
        local frame, name, value = ...
        local env = debug.getfenv(frame)
        local fields = env and env[1]
        local handler = fields and rawget(fields, "OnAttributeChanged")
        if type(handler) ~= "function" then
            local ok, direct = pcall(rawget, frame, "OnAttributeChanged")
            if ok then
                handler = direct
            end
        end
        if type(handler) == "function" then
            handler(frame, name, value)
        end
        "#,
        "=(string)",
    ) else {
        return;
    };
    if let Err(error) = protected_lua_pcall_state(
        state,
        Val::Function(dispatcher.gc_ref()),
        &[frame, name, value],
    ) {
        call_error_handler_state(state, &error);
    }
}

pub(super) fn set_attribute_no_handler(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 3);
    if let Some((id, name)) = attribute_write_target(state)? {
        store_simple_attribute(state, id, &name, value)?;
    }
    Ok(0)
}

pub(super) fn clear_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let name =
        attribute_name_argument(state, |state| usage_error(state, 2, ATTRIBUTE_CLEAR_USAGE))?;
    if !can_change_protected_state_for(state, id) {
        super::super::methods_helpers::emit_addon_action_blocked(state, id, "ClearAttribute");
        return Ok(0);
    }
    let Some(name) = name else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let existed = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.attributes.contains_key(&name));
    // No OnAttributeChanged: VERIFIED for Retail and Forever (clean-room 98).
    // Forever SecureHelper.lua:49,80 clears the attribute its handler serves.
    if existed {
        store_simple_attribute(state, id, &name, Val::Nil)?;
    }
    state.push(Val::Bool(existed));
    Ok(1)
}

pub(super) fn clear_attributes(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        super::super::methods_helpers::emit_addon_action_blocked(state, id, "ClearAttributes");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.attributes.clear();
    }
    Ok(0)
}

pub(super) fn execute_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let call = match execute_attribute_call(state)? {
        Ok(call) => call,
        Err(reason) => return push_execute_attribute_failure(state, reason),
    };

    match call.attr {
        Val::Function(_) => execute_function_attribute(state, call.attr, &call.extra_args),
        Val::Str(_) if call.frame_is_protected => {
            execute_snippet_attribute(state, call.frame_id, call.attr, call.extra_args)
        }
        Val::Str(_) => push_execute_attribute_failure(state, "unsupported-unprotected-snippet"),
        _ => push_execute_attribute_failure(state, "attribute-missing"),
    }
}

struct ExecuteAttributeCall {
    frame_id: u64,
    frame_is_protected: bool,
    attr: Val,
    extra_args: Vec<Val>,
}

fn execute_attribute_call(
    state: &mut LuaState,
) -> LuaResult<Result<ExecuteAttributeCall, &'static str>> {
    let id = frame_id_from_stack(state, 1)?;
    let name = attribute_name_argument(state, |state| {
        runtime_error_with_taint(state, ATTRIBUTE_EXECUTE_USAGE)
    })?;
    let Some(name) = name else {
        return Ok(Err("attribute-missing"));
    };
    let (attr, frame_is_protected) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let attr = frame.and_then(|frame| frame.attributes.get(name.as_str()).cloned());
        let frame_is_protected = frame.is_some_and(|frame| frame.is_protected);
        (attr, frame_is_protected)
    };
    let attr = attribute_to_val(state, attr.as_ref());
    let nargs = (state.top as i32 - state.base as i32) as usize;
    let extra_args = (3..=nargs)
        .map(|index| stack_val(state, index as i32))
        .collect::<Vec<_>>();
    Ok(Ok(ExecuteAttributeCall {
        frame_id: id,
        frame_is_protected,
        attr,
        extra_args,
    }))
}

fn execute_function_attribute(
    state: &mut LuaState,
    attr: Val,
    extra_args: &[Val],
) -> LuaResult<u32> {
    let results =
        protected_lua_pcall_state(state, attr, extra_args).map_err(|error| error.to_string());
    push_execute_attribute_result(state, results)
}

fn execute_snippet_attribute(
    state: &mut LuaState,
    frame_id: u64,
    attr: Val,
    extra_args: Vec<Val>,
) -> LuaResult<u32> {
    let Some(body) = val_to_string(state, attr) else {
        return push_execute_attribute_failure(state, "attribute-missing");
    };
    let Ok(snippet) = compile_execute_attribute_snippet(state, &body) else {
        return push_execute_attribute_failure(state, "snippet-compile-failed");
    };
    let mut args = Vec::with_capacity(extra_args.len() + 1);
    args.push(frame_ref(state, frame_id)?);
    args.extend(extra_args);
    let results = protected_lua_pcall_state(state, Val::Function(snippet.gc_ref()), &args)
        .map_err(|error| error.to_string());
    push_execute_attribute_result(state, results)
}

fn compile_execute_attribute_snippet(
    state: &mut LuaState,
    body: &str,
) -> LuaResult<rilua::Function> {
    let loader = state.load(&format!("return function(self, ...) {body} end"))?;
    let closure = call_function_state(state, Val::Function(loader.gc_ref()), &[])?;
    let Val::Function(func_ref) = closure else {
        return Err(rilua::runtime_error(
            "ExecuteAttribute: snippet loader did not return a function",
        ));
    };
    Ok(rilua::Function::from_gc_ref(func_ref))
}

fn push_execute_attribute_result(
    state: &mut LuaState,
    results: Result<Vec<Val>, String>,
) -> LuaResult<u32> {
    match results {
        Ok(values) => {
            state.push(Val::Bool(true));
            let return_count = values.len() as u32 + 1;
            for value in values {
                state.push(value);
            }
            Ok(return_count)
        }
        Err(error) => push_execute_attribute_failure(state, &error),
    }
}

fn push_execute_attribute_failure(state: &mut LuaState, reason: &str) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    let reason = create_string(state, reason);
    state.push(reason);
    Ok(2)
}

pub(super) fn set_frame_ref(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let label_val = stack_val(state, 2);
    let frame_val = stack_val(state, 3);
    let Some(label) = val_to_string(state, label_val) else {
        return Ok(0);
    };
    store_simple_attribute(state, id, &format!("_frame-{label}"), frame_val)?;
    Ok(0)
}

pub(super) fn get_frame_ref(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let label_val = stack_val(state, 2);
    let Some(label) = val_to_string(state, label_val) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let attr = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|frame| {
            frame
                .attributes
                .get(format!("_frame-{label}").as_str())
                .cloned()
        })
    };
    let attr = attribute_to_val(state, attr.as_ref());
    state.push(attr);
    Ok(1)
}

pub(super) fn set_forbidden(state: &mut LuaState) -> LuaResult<u32> {
    // The native gate runs before the self argument is read.
    if refuse_tainted_secure_call(state)? {
        return Ok(0);
    }
    let id = frame_id_from_stack(state, 1)?;
    {
        // TODO: combat lockdown check
        let forbidden = match stack_val(state, 2) {
            Val::Bool(b) => b,
            _ => true,
        };
        let mut sim = borrow_state_mut(state)?;
        if let Some(frame) = sim.widgets.get_mut(id) {
            frame.forbidden = forbidden;
        }
        Ok(0)
    }
}

pub(super) fn has_access_constraints(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack_unrestricted(state, 1)?;
    let sim = borrow_state(state)?;
    let has_access_constraints = sim
        .widgets
        .get(id)
        .map(|frame| frame.forbidden || frame.access_restrictions != 0)
        .unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(has_access_constraints));
    Ok(1)
}

pub(super) fn is_forbidden(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack_unrestricted(state, 1)?;
    let sim = borrow_state(state)?;
    let val = sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.forbidden || frame.is_fully_locked_down());
    drop(sim);
    state.push(Val::Bool(val));
    Ok(1)
}

/// Unlike the method gate, this reports lockdown to secure callers too
/// (VERIFIED on Mists, clean-room 103).
pub(super) fn can_change_protected_state(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let allowed = !lockdown_covers_frame(&*borrow_state(state)?, id);
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(super) fn set_pass_through_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let nargs = (state.top as i32 - state.base as i32) as usize;
    let buttons = (2..=nargs)
        .filter_map(|index| val_to_string(state, stack_val(state, index as i32)))
        .map(|button| button.to_ascii_lowercase())
        .collect();
    if !can_change_protected_state_for(state, id) {
        super::super::methods_helpers::emit_addon_action_blocked(
            state,
            id,
            "SetPassThroughButtons",
        );
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.pass_through_buttons = buttons;
    }
    Ok(0)
}

pub(super) fn set_flattens_render_layers(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let flatten = matches!(stack_val(state, 2), Val::Bool(b) if b);
    borrow_state_mut(state)?.set_frame_flattens_render_layers(id, flatten);
    Ok(0)
}

pub(super) fn set_motion_scripts_while_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = matches!(stack_val(state, 2), Val::Bool(b) if b);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.motion_scripts_while_disabled = enabled;
    }
    Ok(0)
}

pub(super) fn get_motion_scripts_while_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let val = sim
        .widgets
        .get(id)
        .map(|f| f.motion_scripts_while_disabled)
        .unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(val));
    Ok(1)
}

pub(super) fn set_clips_children(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let clips = matches!(stack_val(state, 2), Val::Bool(b) if b);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id)
        && frame.clips_children != clips
    {
        frame.clips_children = clips;
        sim.widgets.mark_visual_dirty(id);
        sim.invalidate_strata_buckets();
    }
    Ok(0)
}

pub(super) fn does_clip_children(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let val = sim
        .widgets
        .get(id)
        .map(|f| f.clips_children)
        .unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(val));
    Ok(1)
}

pub(super) fn set_hit_rect_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        super::super::methods_helpers::emit_addon_action_blocked(state, id, "SetHitRectInsets");
        return Ok(0);
    }
    let l = val_to_f32(stack_val(state, 2), 0.0);
    let r = val_to_f32(stack_val(state, 3), 0.0);
    let t = val_to_f32(stack_val(state, 4), 0.0);
    let b = val_to_f32(stack_val(state, 5), 0.0);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.hit_rect_insets = (l, r, t, b);
    }
    Ok(0)
}

pub(super) fn get_hit_rect_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (l, r, t, b) = sim
        .widgets
        .get(id)
        .map(|f| f.hit_rect_insets)
        .unwrap_or((0.0, 0.0, 0.0, 0.0));
    drop(sim);
    state.push(Val::Num(l as f64));
    state.push(Val::Num(r as f64));
    state.push(Val::Num(t as f64));
    state.push(Val::Num(b as f64));
    Ok(4)
}
