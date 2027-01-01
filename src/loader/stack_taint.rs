use super::error::LoadError;
use crate::lua_api::LoaderEnv;
use crate::lua_api::taint::set_frame_taint;
pub(crate) use sim_base::loader::stack_taint::clear;
pub(crate) use sim_base::loader::stack_taint::restore;
pub(crate) use sim_base::loader::stack_taint::with_source;
use std::convert::Infallible;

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
    if declares(frame) {
        return apply();
    }
    let chain = crate::xml::get_template_chain(inherits);
    let Some(entry) = chain.iter().rev().find(|entry| declares(&entry.frame)) else {
        return apply();
    };
    let source = env
        .with_state(|state| crate::lua_api::globals::create_frame::template_source(state, entry))
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    with_loader_source(env, source.as_deref(), apply)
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
