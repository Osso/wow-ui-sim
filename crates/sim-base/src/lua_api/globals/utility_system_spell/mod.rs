pub mod spell_api;
use crate::lua_api::script_helpers::call_reporting_before_unwind;
use crate::lua_api::script_helpers::report_script_error;
use crate::lua_api::taint::keep_frame_taint;
#[cfg(modern_retail_api)]
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use spell_api::own_cast_is_secret;
pub(crate) use spell_api::unit_health_values;

#[cfg(modern_retail_api)]
pub fn table_wipe(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(table) = stack_val(state, 1) else {
        return Err(rilua::stdlib::type_error(state, 0, "table"));
    };
    wipe_table(state, table)
}

/// Clears the table and pushes it.
pub fn wipe_table(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<u32> {
    super::real::table_freeze::ensure_mutable(state, table_ref)?;
    let mut keys = Vec::new();
    if let Some(table) = state.gc.tables.get(table_ref) {
        let mut key = Val::Nil;
        while let Some((next_key, _)) = table.next(key, &state.gc.string_arena)? {
            keys.push(next_key);
            key = next_key;
        }
    }

    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        for key in keys {
            let _ = table.raw_set(key, Val::Nil, &state.gc.string_arena);
        }
    }
    state.gc.barrier_back(table_ref);
    state.push(Val::Table(table_ref));
    Ok(1)
}

/// VERIFIED (requests 97 and 593): the function starts with the source of the caller, which the
/// caller has again after the call.
pub fn call_with_caller_taint(state: &mut LuaState, func: Val, args: &[Val]) -> u32 {
    keep_frame_taint(state, |state| call_and_report(state, func, args))
}

/// Request 97 Q2: the error handler runs before the unwind, the caller
/// continues, and a failed call returns nothing. The results are left on the
/// stack; their number is returned.
pub fn call_and_report(state: &mut LuaState, func: Val, args: &[Val]) -> u32 {
    call_reporting_before_unwind(state, func, args, report_script_error)
}
