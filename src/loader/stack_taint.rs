use crate::lua_api::LoaderEnv;
use crate::lua_api::taint::{
    clear_active_stack_taint, restore_active_stack_taint, set_frame_taint,
};
use rilua::vm::state::LuaState;
use std::convert::Infallible;

pub(crate) type StackTaints = Vec<Option<String>>;

pub(crate) fn clear(state: &mut LuaState) -> StackTaints {
    clear_active_stack_taint(state)
}

pub(crate) fn restore(state: &mut LuaState, saved_taints: StackTaints) {
    restore_active_stack_taint(state, saved_taints);
}

pub(crate) fn with_secure_stack<T, E>(
    state: &mut LuaState,
    f: impl FnOnce(&mut LuaState) -> Result<T, E>,
) -> Result<T, E> {
    with_source(state, None, f)
}

/// Run `f` under `source` instead of the caller's taint, then restore the caller.
pub(crate) fn with_source<T>(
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

/// [`with_source`] for loader work that borrows the state itself.
pub(crate) fn with_loader_source<T>(
    env: &LoaderEnv<'_>,
    source: Option<&str>,
    f: impl FnOnce() -> T,
) -> T {
    let Ok(saved_taints) = env.with_state(|state| {
        let saved_taints = clear(state);
        set_frame_taint(state, source);
        Ok::<_, Infallible>(saved_taints)
    });
    let result = f();
    let Ok(()) = env.with_state(|state| {
        restore(state, saved_taints);
        Ok::<_, Infallible>(())
    });
    result
}
