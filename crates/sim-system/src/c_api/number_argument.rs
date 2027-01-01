//! The number readers of the client API and their error texts.
//!
//! VERIFIED on Retail, PTR, Forever and Mists (clean room answers 348 and 350): a bad number, a
//! table, a boolean, a function and a text that is no number give `<reason> - <usage>`. nil gives
//! the usage alone. A secret value gives `<usage>. <secret reason>`, before the number test.
//! Contract: `docs/specs/number-argument-errors.md`.

use super::helpers::{bad_argument, require_untainted_value};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::number_argument::NumberKind;
pub(crate) use sim_base::c_api::number_argument::read_number;
pub(crate) use sim_base::c_api::number_argument::read_usage_number;
pub(crate) use sim_base::c_api::number_argument::truncated_integer;
pub(crate) use sim_base::c_api::number_argument::usage_function;

/// The integer of enum argument `index`; the caller tests that it is a value of the enum. nil
/// gives the usage alone. Another value that is no number is 0 (VERIFIED on Retail, INFERRED on
/// the other clients; answer 350). The form of the number in the overflow text is INFERRED.
pub fn read_enum_number(state: &LuaState, index: i32, usage: &str) -> LuaResult<i32> {
    let (value, _) = require_untainted_value(state, index, usage)
        .map_err(|reason| bad_argument(index, usage_function(usage), &reason))?;
    if value.is_nil() {
        return Err(bad_argument(index, usage_function(usage), usage));
    }
    truncated_integer(coerce_number(state, value).unwrap_or(0.0))
}
