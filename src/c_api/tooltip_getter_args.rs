//! Secret-checked argument readers shared by the `C_TooltipInfo` selectors.
//!
//! The numbers come from the common readers of the client API (`number_argument.rs`): the documented
//! type of an argument selects the reader. Contract: `docs/specs/number-argument-errors.md`.

use super::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::table_security::{can_access_secrets, is_secret_value, unwrap_secret};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Apply the currently modelled AllowedWhenUntainted policy using the
/// native argument-error wording. R7's other access-mode messages are unknown
/// to the VM and are not inferred here.
pub(crate) fn allowed_when_untainted(
    state: &LuaState,
    position: i32,
    api_name: &str,
) -> LuaResult<Val> {
    let value = stack_val(state, position);
    if is_secret_value(state, value) && !can_access_secrets(state) {
        return Err(rilua::runtime_error(format!(
            "{api_name}: Secret values are only allowed during untainted execution for this argument."
        )));
    }
    unwrap_secret(state, value)
}

/// A signed number, truncated toward zero.
pub(crate) fn signed(state: &LuaState, position: i32, usage: &str) -> LuaResult<i32> {
    read_usage_number(state, position, NumberKind::Int32, usage).map(|number| number.trunc() as i32)
}

/// An optional signed number. An absent argument or nil is no error.
pub(crate) fn optional_signed(
    state: &LuaState,
    position: i32,
    usage: &str,
) -> LuaResult<Option<i32>> {
    if stack_val(state, position).is_nil() {
        return Ok(None);
    }
    signed(state, position, usage).map(Some)
}

/// The signed number of a record. No record has a negative number, so that is 0.
pub(crate) fn record_id(state: &LuaState, position: i32, usage: &str) -> LuaResult<u32> {
    signed(state, position, usage).map(|number| u32::try_from(number).unwrap_or(0))
}

/// An optional unsigned number. An absent argument or nil is no error.
pub(crate) fn optional_unsigned(
    state: &LuaState,
    position: i32,
    usage: &str,
) -> LuaResult<Option<u32>> {
    if stack_val(state, position).is_nil() {
        return Ok(None);
    }
    read_usage_number(state, position, NumberKind::Uint32, usage)
        .map(|number| Some(number.trunc() as u32))
}

/// An optional boolean: nil is false, each other value counts as in Lua (answer 492).
pub(crate) fn optional_bool(state: &LuaState, position: i32, usage: &str) -> LuaResult<bool> {
    allowed_when_untainted(state, position, tooltip_api_name(usage)).map(|value| value.is_truthy())
}

/// Convert the GUID reader's string-or-number inputs without inventing an
/// identity mapping. An unparseable string is a miss, as in the native reader.
pub(crate) fn round7_guid(state: &LuaState, position: i32, usage: &str) -> LuaResult<String> {
    let value = allowed_when_untainted(state, position, tooltip_api_name(usage))?;
    match value {
        Val::Num(number) => Ok(number.to_string()),
        Val::Str(_) => Ok(val_to_string(state, value).unwrap_or_default()),
        _ => Err(rilua::runtime_error(usage.to_string())),
    }
}

/// `C_TooltipInfo.GetItem` of `Usage: local data = C_TooltipInfo.GetItem(slot)`.
pub(crate) fn tooltip_api_name(usage: &str) -> &str {
    usage
        .strip_prefix("Usage: local data = ")
        .and_then(|name| name.split_once('(').map(|(name, _)| name))
        .unwrap_or("C_TooltipInfo")
}

/// One-based index argument (Round 6 §GetBuybackItem(a); the same reader family
/// serves the loot getters and `GetTotem`).
///
/// VERIFIED: the accepted domain is 0 to 4294967295, and the value is reduced by 1.0
/// then truncated toward zero with no integral test, so 1.9 selects the first entry.
/// A raw 0 becomes unsigned all-ones, which the caller's live-count bound rejects
/// like any other past-count index.
///
/// `None` means "past the end of the list": the caller publishes its miss arm.
pub(crate) fn one_based_index(
    state: &LuaState,
    position: i32,
    usage: &str,
) -> LuaResult<Option<usize>> {
    let number = read_usage_number(state, position, NumberKind::Uint32, usage)?;
    let truncated = (number - 1.0).trunc();
    Ok((truncated >= 0.0).then_some(truncated as usize))
}

/// A `luaIndex` argument for a caller that counts from 1. 0 selects nothing.
pub(crate) fn slot_number(state: &LuaState, position: i32, usage: &str) -> LuaResult<i32> {
    let index = one_based_index(state, position, usage)?;
    Ok(index.map_or(0, |index| i32::try_from(index + 1).unwrap_or(i32::MAX)))
}

/// An optional `luaIndex` argument for a caller that counts from 1.
pub(crate) fn optional_slot_number(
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
pub(crate) fn optional_link(state: &LuaState, position: i32) -> LuaResult<Option<String>> {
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
