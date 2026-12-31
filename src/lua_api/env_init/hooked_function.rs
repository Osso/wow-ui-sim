//! The function that `hooksecurefunc` puts in the place of the original.

use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::{
    call_and_push, call_script_hook_protected, current_rust_args, new_rust_script_closure,
    rust_closure_upvalues,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The name of the closure: a test finds the replacement functions with it.
const HOOKED_FUNCTION_NAME: &str = "HookedFunction";

/// Build the replacement of `original` that also runs `hook`: a native function (INFERRED from
/// Wowless: `CreateFrame` with the hook of `SmartNavigation.lua` is no Lua function), a new one
/// for each hook (VERIFIED, answer 593). It keeps the source of the installer for a hook without
/// its own.
pub(super) fn build_hooked_function(state: &mut LuaState) -> LuaResult<u32> {
    let installer = crate::lua_api::taint::current_stack_taint(state).map_or(Val::Nil, |taint| {
        Val::Str(state.gc.intern_string(taint.as_bytes()))
    });
    let upvalues = vec![stack_val(state, 1), stack_val(state, 2), installer];
    let replacement =
        new_rust_script_closure(state, call_hooked_function, HOOKED_FUNCTION_NAME, upvalues);
    state.push(replacement);
    Ok(1)
}

/// The original runs first and its error goes to the caller. The error of the hook goes to the
/// error handler. The results are those of the original.
fn call_hooked_function(state: &mut LuaState) -> LuaResult<u32> {
    let upvalues = rust_closure_upvalues(state)?;
    let args = current_rust_args(state);
    let count = call_and_push(state, upvalues[0], &args)?;
    let installer = val_to_string(state, upvalues[2]);
    call_script_hook_protected(state, upvalues[1], installer, &args);
    Ok(count)
}
