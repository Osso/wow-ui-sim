//! Reads from the supplied being-edited event and its invite list.
use super::civil;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

pub fn read_invite_index(state: &mut LuaState, usage: &str) -> LuaResult<Option<usize>> {
    let index = civil::numeric_argument(state, 1)?
        .filter(|n| n.is_finite() && *n >= 0.0 && *n <= f64::from(u32::MAX))
        .ok_or_else(|| runtime_error(usage.to_owned()))?;
    Ok(usize::try_from((index - 1.0) as i64).ok())
}
