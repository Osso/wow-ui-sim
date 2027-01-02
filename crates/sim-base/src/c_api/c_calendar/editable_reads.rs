//! Reads from the supplied being-edited event and its invite list.
use super::civil;
use crate::lua_api::globals::real::usage_errors::usage_error;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn read_invite_index(state: &mut LuaState, usage: &str) -> LuaResult<Option<usize>> {
    let index = civil::numeric_argument(state, 1)?
        .filter(|n| n.is_finite() && *n >= 0.0 && *n <= f64::from(u32::MAX))
        .ok_or_else(|| usage_error(state, 1, usage))?;
    Ok(usize::try_from((index - 1.0) as i64).ok())
}
