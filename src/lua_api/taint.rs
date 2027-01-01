//! WoW taint integration for rilua.

use rilua::LuaApiMut;
use rilua::vm::state::LuaState;

/// The taint source of the text of a macro or a script (clean-room answer 432).
pub(crate) const MACRO_TAINT: &str = "";

/// Enable taint tracking on the rilua state.
pub fn enable_taint_mode(lua: &mut rilua::Lua) {
    lua.state_mut().taint_mode = true;
}

/// Stamp addon taint on a compiled function.
///
/// Rilua owns generation-safe weak closure keys, so collected closures cannot
/// transfer their taint to a later allocation in the same arena slot.
pub fn stamp_addon_taint_state(
    state: &mut LuaState,
    func: &rilua::Function,
    addon_name: &str,
) -> rilua::LuaResult<()> {
    rilua::stdlib::taint::set_closure_taint(state, func.gc_ref(), Some(addon_name))
}

/// Set taint for the current frame before dispatching a script handler.
pub fn set_frame_taint(state: &mut LuaState, addon_name: Option<&str>) {
    if let Some(ci) = state.call_stack.get_mut(state.ci) {
        ci.taint = addon_name.map(|s| s.to_string());
    }
}

/// Include every active caller: a tainted addon cannot hide behind an untainted callee.
pub(crate) fn is_active_stack_tainted(state: &LuaState) -> bool {
    state.call_stack[..=state.ci]
        .iter()
        .any(|frame| frame.taint.is_some())
}

/// The taint `debug.getstacktaint()` reports: the innermost tainted frame.
pub(crate) fn current_stack_taint(state: &LuaState) -> Option<String> {
    state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| frame.taint.clone())
}

pub(crate) fn runtime_error_with_taint(state: &LuaState, message: &str) -> rilua::LuaError {
    rilua::runtime_error(message_with_taint(state, message))
}

pub(crate) fn message_with_taint(state: &LuaState, message: &str) -> String {
    let taint = rilua::api::stack_taint_origin(state)
        .map(|origin| format!("Lua Taint: {origin}"))
        .unwrap_or_else(|| "No Lua Taint".to_owned());
    format!("{message}\n{taint}")
}

/// Append the taint line only when the caller is tainted.
pub(crate) fn error_with_taint_if_tainted(state: &LuaState, message: &str) -> rilua::LuaError {
    let taint = rilua::api::stack_taint_origin(state)
        .map(|origin| format!("\nLua Taint: {origin}"))
        .unwrap_or_default();
    rilua::runtime_error(format!("{message}{taint}"))
}

/// VERIFIED (F5): only a tagged Lua closure installs its own tag. Any other
/// function runs under the source stored for its script or hook.
pub(crate) fn tagged_lua_closure_taint(state: &mut LuaState, value: rilua::Val) -> Option<String> {
    let rilua::Val::Function(func_ref) = value else {
        return None;
    };
    if !matches!(
        state.gc.closures.get(func_ref),
        Some(rilua::vm::closure::Closure::Lua(_))
    ) {
        return None;
    }
    rilua::stdlib::taint::get_closure_taint(state, func_ref)
}

pub fn clear_active_stack_taint(state: &mut LuaState) -> Vec<Option<String>> {
    let active_depth = state.ci.saturating_add(1);
    let mut saved_taints = Vec::with_capacity(active_depth);
    for call_info in state.call_stack.iter_mut().take(active_depth) {
        saved_taints.push(call_info.taint.clone());
        call_info.taint = None;
    }
    saved_taints
}

pub fn restore_active_stack_taint(state: &mut LuaState, saved_taints: Vec<Option<String>>) {
    for (call_info, taint) in state.call_stack.iter_mut().zip(saved_taints) {
        call_info.taint = taint;
    }
}
