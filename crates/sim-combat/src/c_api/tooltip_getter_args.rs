//! Secret-checked argument readers shared by the `C_TooltipInfo` selectors.
//!
//! The numbers come from the common readers of the client API (`number_argument.rs`): the documented
//! type of an argument selects the reader. Contract: `docs/specs/number-argument-errors.md`.

use super::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::tooltip_getter_args::allowed_when_untainted;
pub(crate) use sim_base::c_api::tooltip_getter_args::signed;
pub(crate) use sim_base::c_api::tooltip_getter_args::slot_number;
pub(crate) use sim_base::c_api::tooltip_getter_args::tooltip_api_name;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

/// The signed number of a record. No record has a negative number, so that is 0.
pub fn record_id(state: &LuaState, position: i32, usage: &str) -> LuaResult<u32> {
    signed(state, position, usage).map(|number| u32::try_from(number).unwrap_or(0))
}

/// An optional unsigned number. An absent argument or nil is no error.
pub fn optional_unsigned(state: &LuaState, position: i32, usage: &str) -> LuaResult<Option<u32>> {
    if stack_val(state, position).is_nil() {
        return Ok(None);
    }
    read_usage_number(state, position, NumberKind::Uint32, usage)
        .map(|number| Some(number.trunc() as u32))
}

/// Convert the GUID reader's string-or-number inputs without inventing an
/// identity mapping. An unparseable string is a miss, as in the native reader.
pub fn round7_guid(state: &LuaState, position: i32, usage: &str) -> LuaResult<String> {
    let value = allowed_when_untainted(state, position, tooltip_api_name(usage))?;
    match value {
        Val::Num(number) => Ok(number.to_string()),
        Val::Str(_) => Ok(val_to_string(state, value).unwrap_or_default()),
        _ => Err(usage_error(state, position, usage)),
    }
}

/// An optional `luaIndex` argument for a caller that counts from 1.
pub fn optional_slot_number(
    state: &LuaState,
    position: i32,
    usage: &str,
) -> LuaResult<Option<i32>> {
    if stack_val(state, position).is_nil() {
        return Ok(None);
    }
    slot_number(state, position, usage).map(Some)
}

/// Optional owning-item link; WM94 §5 accepts a string or a number-convertible
/// value and skips a missing/nil one. The present value is secret-checked before
/// conversion; its parsed item fields only feed the native spell request.
pub fn optional_link(state: &LuaState, position: i32) -> LuaResult<Option<String>> {
    let value = unwrap_secret(state, stack_val(state, position))?;
    if value.is_nil() {
        return Ok(None);
    }
    crate::lua_api::methods::val_to_string(state, value)
        .map(Some)
        .ok_or_else(|| {
            rilua::runtime_error(format!("expected a link value at argument {position}"))
        })
}
