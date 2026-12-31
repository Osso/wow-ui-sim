//! `ProcessExceptionClient`: the error report that Lua gives to the client (clean-room 549).
//! Contract: `docs/specs/lua-error-reporting.md`.

use super::stdlib_arguments::required_text;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionReport {
    pub description: String,
    pub summary: String,
    pub lua_frames_to_skip: u32,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "ProcessExceptionClient", process_exception)
}

/// The simulator keeps the last report for the host; it sends nothing.
fn process_exception(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: ProcessExceptionClient(description, summary, luaFramesToSkip)";
    let report = ExceptionReport {
        description: required_text(state, 1, usage)?,
        summary: required_text(state, 2, usage)?,
        lua_frames_to_skip: read_usage_number(state, 3, NumberKind::Uint32, usage)? as u32,
    };
    borrow_state_mut(state)?.last_exception_report = Some(report);
    Ok(0)
}
