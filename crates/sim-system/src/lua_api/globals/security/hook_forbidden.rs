//! `setsecurehookforbidden(function)`: `hooksecurefunc` refuses a marked function.
//! Evidence: answer 375 b1-b8, `docs/specs/secure-hook-forbidden.md`.

use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

use crate::lua_api::methods::registry_get;
use crate::lua_bridge::stack_val;

/// The weak set of marked functions; `shared_bootstrap.lua` creates it.
const FORBIDDEN_HOOKS_KEY: &str = "__secure_hook_forbidden";

pub(super) fn setsecurehookforbidden(state: &mut LuaState) -> LuaResult<u32> {
    let function = stack_val(state, 1);
    if !matches!(function, Val::Function(_)) {
        return Err(plain_usage_error(
            state,
            "Usage: setsecurehookforbidden(function)",
        ));
    }
    if crate::lua_api::taint::is_active_stack_tainted(state) {
        return Err(runtime_error(
            "setsecurehookforbidden(): cannot call from a tainted context",
        ));
    }
    let Val::Table(marks) = registry_get(state, FORBIDDEN_HOOKS_KEY) else {
        return Err(runtime_error("the set of forbidden hooks is missing"));
    };
    rilua::Table::from_gc_ref(marks).raw_set(state, function, Val::Bool(true))?;
    state.gc.barrier_back(marks);
    Ok(0)
}

pub(super) fn is_forbidden_hook(state: &mut LuaState, function: Val) -> bool {
    let Val::Table(marks) = registry_get(state, FORBIDDEN_HOOKS_KEY) else {
        return false;
    };
    let marked = state
        .gc
        .tables
        .get(marks)
        .map(|marks| marks.get(function, &state.gc.string_arena));
    marked.is_some_and(|mark| !matches!(mark, Val::Nil))
}
