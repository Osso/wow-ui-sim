use crate::lua_api::methods::{call_function_state, table_get};
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

pub fn math_table(
    state: &mut LuaState,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    let math_key = state.gc.intern_string_static(b"math");
    let Some(global) = state.gc.tables.get(state.global) else {
        return Err(runtime_error("global table has been collected"));
    };
    let Val::Table(math) = global.get_str(math_key, &state.gc.string_arena) else {
        return Err(runtime_error("math table is unavailable"));
    };
    Ok(math)
}

/// An index below `count`, from the Lua function `math.random`. `None` without candidates.
pub fn random_index(state: &mut LuaState, count: usize) -> LuaResult<Option<usize>> {
    if count == 0 {
        return Ok(None);
    }
    let math = math_table(state)?;
    let random = table_get(state, Val::Table(math), "random");
    let result = call_function_state(state, random, &[Val::Num(count as f64)])?;
    let Val::Num(number) = result else {
        return Ok(None);
    };
    Ok(Some((number as usize).saturating_sub(1)))
}
