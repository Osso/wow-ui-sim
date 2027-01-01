use crate::c_api::luaobject;
use crate::lua_api::methods::{registry_get, registry_set};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::numeric_formatter::formatter_for;

const SHARED_FORMAT_NUMBER_KEY: &str = "__wow_numeric_formatter_format_number";

pub(crate) fn shared_format_number(state: &mut LuaState) -> Val {
    let existing = registry_get(state, SHARED_FORMAT_NUMBER_KEY);
    if existing != Val::Nil {
        return existing;
    }
    let closure = luaobject::rust_closure(
        state,
        format_number,
        "NumericFormatter.FormatNumber",
        Vec::new(),
    );
    registry_set(state, SHARED_FORMAT_NUMBER_KEY, closure);
    closure
}

fn format_number(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let input = stack_val(state, 2);
    let format = formatter_for(state, object)?
        .ok_or_else(|| runtime_error("expected a NumericFormatter"))?;
    let result = format(state, object, input)?;
    state.push(result);
    Ok(1)
}
