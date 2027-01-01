use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn read_numeric_id(state: &mut LuaState, error_message: &'static str) -> LuaResult<f64> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(number) = value else {
        return Err(runtime_error(error_message));
    };
    Ok(number)
}
