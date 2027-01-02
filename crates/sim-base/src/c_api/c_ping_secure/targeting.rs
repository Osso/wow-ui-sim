//! `C_PingSecure` UI receiver and world target selection (WM47 Q8, WM51-F4/F5).

use super::sends::read_number;
use crate::lua_api::globals::real::usage_errors::usage_error;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;

/// WM38: two consecutive numeric-convertible arguments.
pub fn read_cursor_position(state: &LuaState) -> LuaResult<(f32, f32)> {
    let coordinate = |index: i32| {
        let value = unwrap_secret(state, stack_val(state, index))?;
        read_number(state, value)
            .map(|number| number as f32)
            .ok_or_else(|| usage_error(state, index, "Usage: C_PingSecure(mousePosX, mousePosY)"))
    };
    Ok((coordinate(1)?, coordinate(2)?))
}
