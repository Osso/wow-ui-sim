//! `BreakUpLargeNumbers(value, natural)`, see `docs/specs/break-up-large-numbers.md`. The numbers have
//! the form of the spell texts. The argument errors and the rejection of a secret `natural` are local policy.

use super::unit_secret_predicates::inspect_number_argument;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use crate::spell_description_resolver::amount_text::large_number_text;
use rilua::table_security::{is_secret_value, wrap_host_secret_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn break_up_large_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let (number, secret, natural) = read_arguments(state)?;
    let text = large_number_text(&*borrow_state(state)?, number, natural);
    let text = if secret {
        wrap_host_secret_string(state, &text)
    } else {
        Val::Str(state.gc.intern_string(text.as_bytes()))
    };
    state.push(text);
    Ok(1)
}

/// The number, whether it is secret, and `natural`.
fn read_arguments(state: &LuaState) -> LuaResult<(f64, bool, bool)> {
    let natural = stack_val(state, 2);
    if is_secret_value(state, natural) {
        return Err(runtime_error(
            "BreakUpLargeNumbers argument #2 must not be secret",
        ));
    }
    let number = inspect_number_argument(state, stack_val(state, 1));
    let Some((number, secret)) = number.filter(|(number, _)| number.is_finite()) else {
        return Err(runtime_error(
            "BreakUpLargeNumbers argument #1 must be a finite number",
        ));
    };
    match natural {
        Val::Nil => Ok((number, secret, false)),
        Val::Bool(natural) => Ok((number, secret, natural)),
        _ => Err(runtime_error(
            "BreakUpLargeNumbers argument #2 must be a boolean or nil",
        )),
    }
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "BreakUpLargeNumbers", break_up_large_numbers)?;
    register_abbreviations(lua)
}

fn register_abbreviations(lua: &mut rilua::Lua) -> LuaResult<()> {
    // LocalizationDocumentation.lua:10-39 (Retail and Forever); the breakpoint
    // model is the C_StringUtil abbreviated-number formatter.
    let abbreviate = crate::c_api::abbreviated_number_formatter::abbreviate_number;
    LuaApiMut::register_function(lua, "AbbreviateNumbers", abbreviate)?;
    LuaApiMut::register_function(lua, "AbbreviateLargeNumbers", abbreviate)
}
