//! `securecallmethod(obj, name, ...)` — calls `obj[name](obj, ...)` via
//! `securecall`: the method is looked up without its metatable.

use rilua::vm::{gc::arena::GcRef, state::LuaState, string::LuaString, table::Table};
use rilua::{LuaResult, Val};

use crate::lua_api::globals::utility_system_spell::call_with_secure_taint;
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_bridge::stack_val;

pub(super) fn securecallmethod(state: &mut LuaState) -> LuaResult<u32> {
    let (object, method_name) = receiver_and_method_name(state)?;
    let method = lookup_method_on_table(state, object, method_name);
    let arguments = gather_self_and_extra_args(state, object);
    dispatch_securecall(state, method, &arguments)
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

/// Invoke the method as `securecall` does.
fn dispatch_securecall(state: &mut LuaState, method: Val, args: &[Val]) -> LuaResult<u32> {
    if method == Val::Nil {
        call_error_handler_state(state, "attempt to call a nil value");
        return Ok(0);
    }
    Ok(call_with_secure_taint(state, method, args))
}
