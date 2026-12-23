use super::error::LoadError;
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

/// Run `apply` for an XML slot under the source of its declaration: the running
/// source when the element declares the slot, else that of the innermost
/// template that does.
pub(crate) fn with_slot_source<T>(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    declares: impl Fn(&crate::xml::FrameXml) -> bool,
    apply: impl FnOnce() -> Result<T, LoadError>,
) -> Result<T, LoadError> {
    let source = slot_source(env, frame, inherits, declares)?;
    with_optional_source(env, &source, apply)
}

/// The template source of an XML slot; `None` keeps the running source.
pub(crate) type SlotSource = Option<Option<String>>;

pub(crate) fn slot_source(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    declares: impl Fn(&crate::xml::FrameXml) -> bool,
) -> Result<SlotSource, LoadError> {
    if declares(frame) {
        return Ok(None);
    }
    let chain = crate::xml::get_template_chain(inherits);
    let Some(entry) = chain.iter().rev().find(|entry| declares(&entry.frame)) else {
        return Ok(None);
    };
    env.with_state(|state| crate::lua_api::globals::create_frame::template_source(state, entry))
        .map(Some)
        .map_err(|error| LoadError::Lua(error.to_string()))
}

pub(crate) fn with_optional_source<T>(
    env: &LoaderEnv<'_>,
    source: &SlotSource,
    apply: impl FnOnce() -> T,
) -> T {
    match source {
        Some(source) => with_loader_source(env, source.as_deref(), apply),
        None => apply(),
    }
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
