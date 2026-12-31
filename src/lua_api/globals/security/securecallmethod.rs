//! `securecallmethod(obj, name, ...)` — calls `obj[name](obj, ...)` protected: the method is looked
//! up without its metatable.
//!
//! VERIFIED (clean-room answer 593; Retail, PTR, Forever and Mists): the call keeps the source of
//! the caller, and the lookup of a tagged method installs its source. The caller has its former
//! source again after the call.

use rilua::vm::{gc::arena::GcRef, state::LuaState, string::LuaString, table::Table};
use rilua::{LuaResult, Val};

use crate::lua_api::globals::utility_system_spell::call_with_caller_taint;
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::taint::keep_frame_taint;
use crate::lua_bridge::stack_val;

pub(super) fn securecallmethod(state: &mut LuaState) -> LuaResult<u32> {
    let (object, method_name) = receiver_and_method_name(state)?;
    let arguments = gather_self_and_extra_args(state, object);
    keep_frame_taint(state, |state| {
        rilua::api::taint_from_slot(state, object, Val::Str(method_name));
        let method = lookup_method_on_table(state, object, method_name);
        dispatch_securecall(state, method, &arguments)
    })
}

/// VERIFIED (answer 425 B2; the wording is INFERRED outside Retail): a wrong argument raises the
/// standard Lua type error, and a number is no method name.
fn receiver_and_method_name(state: &LuaState) -> LuaResult<(GcRef<Table>, GcRef<LuaString>)> {
    let Val::Table(object) = stack_val(state, 1) else {
        return Err(rilua::stdlib::type_error(state, 0, "table"));
    };
    let Val::Str(method_name) = stack_val(state, 2) else {
        return Err(rilua::stdlib::type_error(state, 1, "string"));
    };
    Ok((object, method_name))
}

/// Look up `method_name` on the table `object` without
/// consulting its metatable.
fn lookup_method_on_table(
    state: &mut LuaState,
    object: GcRef<Table>,
    method_name: GcRef<LuaString>,
) -> Val {
    state
        .gc
        .tables
        .get(object)
        .map(|t| t.get_str(method_name, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

/// Build the argument list `[obj, extras...]` passed through to the callee.
///
/// Stack layout: `[obj, method_name, extra_1, extra_2, ...]`. The method is
/// invoked as `method(obj, extra_1, ...)`, so we keep `obj` and drop the name.
fn gather_self_and_extra_args(state: &LuaState, object: GcRef<Table>) -> Vec<Val> {
    std::iter::once(Val::Table(object))
        .chain((state.base + 2..state.top).map(|slot| state.stack_get(slot)))
        .collect()
}

/// Invoke the method as `securecallfunction` does.
fn dispatch_securecall(state: &mut LuaState, method: Val, args: &[Val]) -> LuaResult<u32> {
    if method == Val::Nil {
        call_error_handler_state(state, "attempt to call a nil value");
        return Ok(0);
    }
    Ok(call_with_caller_taint(state, method, args))
}
