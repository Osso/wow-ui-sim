//! WoW taint integration for rilua.

use rilua::LuaApiMut;
use rilua::vm::callinfo::TaintName;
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
        ci.set_taint(addon_name.map(TaintName::from));
    }
}

/// Include every active caller: a tainted addon cannot hide behind an untainted callee.
pub(crate) fn is_active_stack_tainted(state: &LuaState) -> bool {
    state.call_stack[..=state.ci]
        .iter()
        .any(|frame| frame.taint.is_some())
}

/// The taint `debug.getstacktaint()` reports: the innermost tainted frame.
pub(crate) fn current_stack_taint(state: &LuaState) -> Option<TaintName> {
    rilua::api::innermost_taint(state).cloned()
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
pub(crate) fn tagged_lua_closure_taint(
    state: &mut LuaState,
    value: rilua::Val,
) -> Option<TaintName> {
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

/// The taint of each live frame, from the outermost one on, and whether it is a stamp.
pub(crate) type StackTaints = Vec<(Option<TaintName>, bool)>;

/// Take the taint of every live frame. A function that is called now runs secure, because it
/// has only the taint of its caller.
pub(crate) fn clear_active_stack_taint(state: &mut LuaState) -> StackTaints {
    state.call_stack[..=state.ci]
        .iter_mut()
        .map(|frame| (frame.taint.take(), frame.stamped))
        .collect()
}

pub(crate) fn restore_active_stack_taint(state: &mut LuaState, saved_taints: StackTaints) {
    for (call_info, (taint, stamped)) in state.call_stack.iter_mut().zip(saved_taints) {
        call_info.taint = taint;
        call_info.stamped = stamped;
    }
}

/// Run a native scope: the taint of the functions that it calls does not stay with the running
/// function, as it does after an ordinary call (clean-room answer 625). VERIFIED for scripts,
/// timers, `securecall` and its relatives (593). Any native that delivers to a stored callback
/// needs it: the code that causes the delivery did not call that callback.
pub(crate) fn keep_frame_taint<R>(
    state: &mut LuaState,
    scope: impl FnOnce(&mut LuaState) -> R,
) -> R {
    let depth = state.ci;
    let taint = state.call_stack[depth].taint.clone();
    let result = scope(state);
    state.call_stack[depth].taint = taint;
    result
}
