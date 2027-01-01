//! Private bootstrap callback: no public C_* renderer is installed.
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_system::c_api::seconds_formatter::render::current_locale;
use sim_system::c_api::seconds_formatter::render::integer;
use sim_system::c_api::seconds_formatter::render::read_parts;

use super::units::format_duration_units;
use crate::lua_bridge::stack_val;

pub(super) fn callback(state: &mut LuaState) -> Val {
    let closure = Closure::Rust(RustClosure::new(render, "SecondsFormatter unit renderer"));
    Val::Function(state.gc.alloc_closure(closure))
}

fn render(state: &mut LuaState) -> LuaResult<u32> {
    let parts = read_parts(state)?;
    let Val::Num(width) = stack_val(state, 2) else {
        return Err(runtime_error("duration renderer requires a numeric width"));
    };
    let width = integer(width, 0, 2)?;
    let Val::Num(whitespace) = stack_val(state, 3) else {
        return Err(runtime_error(
            "duration renderer requires a numeric whitespace mode",
        ));
    };
    let whitespace = integer(whitespace, 0, 2)?;
    let locale = current_locale(state)?;
    let text = format_duration_units(&locale, &parts, width, whitespace)
        .map_err(|error| runtime_error(error.to_string()))?;
    let result = state.gc.intern_string(text.as_bytes());
    state.push(Val::Str(result));
    Ok(1)
}
