use crate::lua_api::methods::call_function_state;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn numeric_argument(state: &mut LuaState, index: i32) -> LuaResult<Option<f64>> {
    let value = stack_val(state, index);
    let value = rilua::table_security::unwrap_secret(state, value)?;
    match value {
        Val::Num(number) => Ok(Some(number)),
        Val::Str(_) => {
            let tonumber = crate::c_api::global_val(state, "tonumber");
            let result = call_function_state(state, tonumber, &[value])?;
            Ok(if let Val::Num(number) = result {
                Some(number)
            } else {
                None
            })
        }
        _ => Ok(None),
    }
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
