//! The function that `hooksecurefunc` puts in the place of the original.

use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::{
    call_and_push, call_script_hook_protected, current_rust_args, new_rust_script_closure,
    rust_closure_upvalues,
};
use rilua::vm::callinfo::TaintName;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The name of the closure: a test finds the replacement functions with it.
const HOOKED_FUNCTION_NAME: &str = "HookedFunction";

/// The replacement of `original` that also runs `hook`: a new native closure for each hook
/// (VERIFIED, answers C3 and 593). `installer` is the source for a hook without its own.
pub fn hooked_function(
    state: &mut LuaState,
    original: Val,
    hook: Val,
    installer: Option<&str>,
) -> Val {
    let installer = installer.map_or(Val::Nil, |source| {
        Val::Str(state.gc.intern_string(source.as_bytes()))
    });
    new_rust_script_closure(
        state,
        call_hooked_function,
        HOOKED_FUNCTION_NAME,
        vec![original, hook, installer],
    )
}

/// The original runs first and its error goes to the caller. The error of the hook goes to the
/// error handler. The results are those of the original.
fn call_hooked_function(state: &mut LuaState) -> LuaResult<u32> {
    let upvalues = rust_closure_upvalues(state)?;
    let args = current_rust_args(state);
    let count = call_and_push(state, upvalues[0], &args)?;
    let installer = val_to_string(state, upvalues[2]).map(TaintName::from);
    call_script_hook_protected(state, upvalues[1], installer, &args);
    Ok(count)
}
