//! `SecureCmdOptionParse(options)` returns the first option with a matching
//! condition group and the explicit unit selector from that group.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::lua_api::globals::security::cmd_option::resolve_cmd_option_with_explicit_unit;

pub(super) fn secure_cmd_option_parse(state: &mut LuaState) -> LuaResult<u32> {
    let arg = state.stack_get(state.base);
    let Val::Str(s_ref) = arg else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let text = {
        let lua_str = state
            .gc
            .string_arena
            .get(s_ref)
            .ok_or_else(|| runtime_error("SecureCmdOptionParse: invalid string"))?;
        std::str::from_utf8(lua_str.data())
            .map_err(|_| runtime_error("SecureCmdOptionParse: non-UTF8 string"))?
            .to_owned()
    };
    let selected = {
        let sim = borrow_state(state)?;
        resolve_cmd_option_with_explicit_unit(&text, &sim)
            .map(|(value, unit)| (value.to_owned(), unit.map(str::to_owned)))
    };
    Ok(push_cmd_option_results(state, selected))
}

fn push_cmd_option_results(
    state: &mut LuaState,
    selected: Option<(String, Option<String>)>,
) -> u32 {
    let Some((value, unit)) = selected else {
        return 0;
    };
    let value = Val::Str(state.gc.intern_string(value.as_bytes()));
    state.push(value);
    let unit = unit.map_or(Val::Nil, |unit| {
        Val::Str(state.gc.intern_string(unit.as_bytes()))
    });
    state.push(unit);
    2
}
