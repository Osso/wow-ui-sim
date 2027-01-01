use crate::lua_api::taint::{
    StackTaints, clear_active_stack_taint, restore_active_stack_taint, set_frame_taint,
};
use rilua::vm::state::LuaState;

pub fn clear(state: &mut LuaState) -> StackTaints {
    clear_active_stack_taint(state)
}

pub fn restore(state: &mut LuaState, saved_taints: StackTaints) {
    restore_active_stack_taint(state, saved_taints);
}

pub fn with_secure_stack<T, E>(
    state: &mut LuaState,
    f: impl FnOnce(&mut LuaState) -> Result<T, E>,
) -> Result<T, E> {
    with_source(state, None, f)
}

/// Run `f` under `source` instead of the caller's taint, then restore the caller.
pub fn with_source<T>(
    state: &mut LuaState,
    source: Option<&str>,
    f: impl FnOnce(&mut LuaState) -> T,
) -> T {
    let saved_taints = clear(state);
    set_frame_taint(state, source);
    let result = f(state);
    restore(state, saved_taints);
    result
}
