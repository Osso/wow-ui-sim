//! The number readers of the client API and their error texts.
//!
//! VERIFIED on Retail, PTR, Forever and Mists (clean room answers 348 and 350): a bad number, a
//! table, a boolean, a function and a text that is no number give `<reason> - <usage>`. nil gives
//! the usage alone. A secret value gives `<usage>. <secret reason>`, before the number test.
//! Contract: `docs/specs/number-argument-errors.md`.

use super::helpers::{bad_argument, require_untainted_value};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::ops::RangeInclusive;

/// The number types of the argument readers.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum NumberKind {
    Int32,
    Uint32,
    Float,
    /// `WOWMONEY`: clean-room 507.
    Money,
}

impl NumberKind {
    fn range(self) -> RangeInclusive<f64> {
        match self {
            Self::Int32 => f64::from(i32::MIN)..=f64::from(i32::MAX),
            Self::Uint32 => 0.0..=f64::from(u32::MAX),
            Self::Float => f64::from(f32::MIN)..=f64::from(f32::MAX),
            Self::Money => 0.0..=9_007_199_254_740_991.0,
        }
    }

    /// The digits of the float limits and the money text are INFERRED.
    fn range_reason(self) -> &'static str {
        match self {
            Self::Int32 => "outside of expected range -2147483648 to 2147483647",
            Self::Uint32 => "outside of expected range 0 to 4294967295",
            Self::Float => "outside of expected range -3.402823e+38 to 3.402823e+38",
            Self::Money => "outside of expected range 0 to 9007199254740991",
        }
    }

    /// Only the float reader has its own text for NaN and infinity.
    fn reason(self, number: Option<f64>) -> &'static str {
        match number {
            Some(number) if self == Self::Float && !number.is_finite() => "must be a finite number",
            _ => self.range_reason(),
        }
    }

    fn check(self, number: Option<f64>, usage: &str) -> Result<f64, String> {
        number
            .filter(|number| self.range().contains(number))
            .ok_or_else(|| format!("{} - {usage}", self.reason(number)))
    }
}

/// The number of a value that is not secret, or the text of its argument error.
pub(crate) fn checked_number(
    state: &LuaState,
    value: Val,
    kind: NumberKind,
    usage: &str,
) -> Result<f64, String> {
    if value.is_nil() {
        return Err(usage.to_owned());
    }
    kind.check(coerce_number(state, value), usage)
}

/// The number of argument `index`, or the text of its argument error. A secret value needs an
/// untainted caller. A secret text is no number.
pub(crate) fn number_or_reason(
    state: &LuaState,
    index: i32,
    kind: NumberKind,
    usage: &str,
) -> Result<f64, String> {
    match require_untainted_value(state, index, usage)? {
        (Val::Str(_), true) => kind.check(None, usage),
        (value, _) => checked_number(state, value, kind, usage),
    }
}

/// The number of argument `index` of `function`.
pub(crate) fn read_number(
    state: &LuaState,
    index: i32,
    function: &str,
    kind: NumberKind,
    usage: &str,
) -> LuaResult<f64> {
    number_or_reason(state, index, kind, usage)
        .map_err(|reason| bad_argument(index, function, &reason))
}

/// The number of argument `index` of the function that `usage` describes.
pub(crate) fn read_usage_number(
    state: &LuaState,
    index: i32,
    kind: NumberKind,
    usage: &str,
) -> LuaResult<f64> {
    read_number(state, index, usage_function(usage), kind, usage)
}

/// The integer of enum argument `index`; the caller tests that it is a value of the enum. nil
/// gives the usage alone. Another value that is no number is 0 (VERIFIED on Retail, INFERRED on
/// the other clients; answer 350). The form of the number in the overflow text is INFERRED.
pub(crate) fn read_enum_number(state: &LuaState, index: i32, usage: &str) -> LuaResult<i32> {
    let (value, _) = require_untainted_value(state, index, usage)
        .map_err(|reason| bad_argument(index, usage_function(usage), &reason))?;
    if value.is_nil() {
        return Err(bad_argument(index, usage_function(usage), usage));
    }
    truncated_integer(coerce_number(state, value).unwrap_or(0.0))
}

/// The checked 32-bit reader of the old globals: the range test comes before the truncation.
pub(crate) fn truncated_integer(number: f64) -> LuaResult<i32> {
    if !NumberKind::Int32.range().contains(&number.trunc()) {
        let number = Val::Num(number);
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number}"
        )));
    }
    Ok(number as i32)
}

/// The number of arguments. Call it before anything goes on the stack.
pub(crate) fn passed_arguments(state: &LuaState) -> i32 {
    state.top.saturating_sub(state.base) as i32
}

/// `GetItem` of `Usage: local data = C_TooltipInfo.GetItem(slot)`.
pub(crate) fn usage_function(usage: &str) -> &str {
    let call = usage.split('(').next().unwrap_or(usage);
    call.rsplit(['.', ' ']).next().unwrap_or(call)
}

#[cfg(test)]
mod tests {
    use super::{NumberKind, usage_function};

    #[test]
    fn the_reason_comes_before_the_usage() {
        let text = |kind: NumberKind, number| kind.check(number, "Usage: F(x)").unwrap_err();
        let int32 = "outside of expected range -2147483648 to 2147483647 - Usage: F(x)";
        let uint32 = "outside of expected range 0 to 4294967295 - Usage: F(x)";
        let float = "outside of expected range -3.402823e+38 to 3.402823e+38 - Usage: F(x)";
        for number in [None, Some(f64::NAN), Some(f64::INFINITY), Some(1e300)] {
            assert_eq!(text(NumberKind::Int32, number), int32);
            assert_eq!(text(NumberKind::Uint32, number), uint32);
        }
        assert_eq!(text(NumberKind::Uint32, Some(-1.0)), uint32);
        assert_eq!(text(NumberKind::Float, None), float);
        assert_eq!(text(NumberKind::Float, Some(1e39)), float);
        for number in [f64::NAN, f64::NEG_INFINITY] {
            let finite = "must be a finite number - Usage: F(x)";
            assert_eq!(text(NumberKind::Float, Some(number)), finite);
        }
    }

    #[test]
    fn the_function_name_comes_from_the_usage() {
        for (usage, name) in [
            ("Usage: local a, b = C_A.GetB(c [, d])", "GetB"),
            ("Usage: SetC(index)", "SetC"),
        ] {
            assert_eq!(usage_function(usage), name);
        }
    }
}
