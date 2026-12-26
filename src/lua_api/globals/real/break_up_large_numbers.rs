//! `BreakUpLargeNumbers(value, natural)`, see `docs/specs/break-up-large-numbers.md`. The numbers have
//! the form of the spell texts. The argument errors and the rejection of secrets are local policy.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use crate::spell_description_resolver::amount_text::large_number_text;
use rilua::table_security::is_secret_value;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn break_up_large_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let (number, natural) = read_arguments(state)?;
    let text = large_number_text(&*borrow_state(state)?, number, natural);
    let text = state.gc.intern_string(text.as_bytes());
    state.push(Val::Str(text));
    Ok(1)
}

fn read_arguments(state: &LuaState) -> LuaResult<(f64, bool)> {
    let arguments = [stack_val(state, 1), stack_val(state, 2)];
    for (index, value) in arguments.into_iter().enumerate() {
        if is_secret_value(state, value) {
            return Err(runtime_error(format!(
                "BreakUpLargeNumbers argument #{} must not be secret",
                index + 1
            )));
        }
    }
    let number = match arguments[0] {
        Val::Num(number) if number.is_finite() => number,
        _ => {
            return Err(runtime_error(
                "BreakUpLargeNumbers argument #1 must be a finite number",
            ));
        }
    };
    match arguments[1] {
        Val::Nil => Ok((number, false)),
        Val::Bool(natural) => Ok((number, natural)),
        _ => Err(runtime_error(
            "BreakUpLargeNumbers argument #2 must be a boolean or nil",
        )),
    }
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "BreakUpLargeNumbers", break_up_large_numbers)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    register_abbreviations(lua)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn register_abbreviations(lua: &mut rilua::Lua) -> LuaResult<()> {
    // LocalizationDocumentation.lua:10-39 (Retail and Forever); the breakpoint
    // model is the C_StringUtil abbreviated-number formatter.
    let abbreviate = crate::c_api::abbreviated_number_formatter::abbreviate_number;
    LuaApiMut::register_function(lua, "AbbreviateNumbers", abbreviate)?;
    LuaApiMut::register_function(lua, "AbbreviateLargeNumbers", abbreviate)
}
