//! The number conversion of arguments and the limits of the number types.
//! Contract: `docs/specs/number-argument-errors.md`.

use rilua::Val;
use rilua::vm::state::LuaState;
use std::ffi::{CStr, CString};
use std::ops::RangeInclusive;

/// The number types of the argument readers.
#[derive(Clone, Copy, PartialEq)]
pub enum NumberKind {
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

    pub fn holds(self, number: f64) -> bool {
        self.range().contains(&number)
    }

    /// The number, or the reason of its refusal. `None` is a value that is no number.
    pub fn check(self, number: Option<f64>) -> Result<f64, &'static str> {
        number
            .filter(|number| self.holds(*number))
            .ok_or_else(|| self.reason(number))
    }
}

pub fn coerce_number(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    }
}

pub fn parse_numeric_string(bytes: &[u8]) -> Option<f64> {
    let text = CString::new(bytes).ok()?;
    let mut end = std::ptr::null_mut();
    // strtod reads the terminated CString and returns a pointer within it.
    let number = unsafe { libc::strtod(text.as_ptr(), &mut end) };
    if end == text.as_ptr().cast_mut() {
        return None;
    }
    let remaining = unsafe { CStr::from_ptr(end) }.to_bytes();
    remaining
        .iter()
        .all(u8::is_ascii_whitespace)
        .then_some(number)
}
