//! `ResistancePercent(resistance, casterLevel)`: the damage share that a resistance blocks.
//!
//! VERIFIED for Mists and Retail: the formula, in binary32, and the usage errors.
//! INFERRED for Era, Anniversary, PTR and Forever. See `docs/specs/resistance-percent.md`.

use crate::c_api::parse_numeric_string;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const INT32: std::ops::RangeInclusive<f64> = i32::MIN as f64..=i32::MAX as f64;

pub(super) fn resistance_percent(state: &mut LuaState) -> LuaResult<u32> {
    let (resistance, level) = read_arguments(state)?;
    state.push(Val::Num(f64::from(percent(resistance, level))));
    Ok(1)
}

/// A NaN share, from a resistance that is not finite, gives the cap.
fn percent(resistance: f32, level: i32) -> f32 {
    let level_number = level as f32;
    let constant = match level {
        ..20 => 50.0,
        20..=60 => 2.5 * level_number,
        _ => level_number * level_number - 127.5 * level_number + 4200.0,
    };
    let sum = resistance + constant;
    let share = if sum == 0.0 {
        resistance
    } else {
        resistance / sum
    };
    100.0 * share.min(0.75)
}

/// A numeric string is a number.
fn argument_number(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(string) => state
            .gc
            .string_arena
            .get(string)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    }
}

#[cfg(classic_client_api)]
fn read_arguments(state: &LuaState) -> LuaResult<(f32, i32)> {
    const USAGE: &str = "Usage: ResistancePercent(resistance, casterLevel)";
    let number = |index| argument_number(state, stack_val(state, index));
    let (Some(resistance), Some(level)) = (number(1), number(2)) else {
        return Err(runtime_error(USAGE));
    };
    if !INT32.contains(&level.trunc()) {
        return Err(runtime_error(format!(
            "integer overflow attempting to store {}",
            c_float_text(level)
        )));
    }
    Ok((resistance as f32, level as i32))
}

/// C `%f`. INFERRED: a NaN reads `nan` or `-nan` by its sign bit.
#[cfg(classic_client_api)]
fn c_float_text(number: f64) -> String {
    match (number.is_nan(), number.is_sign_negative()) {
        (true, true) => "-nan".into(),
        (true, false) => "nan".into(),
        (false, _) => format!("{number:.6}"),
    }
}

#[cfg(modern_retail_api)]
fn read_arguments(state: &LuaState) -> LuaResult<(f32, i32)> {
    let resistance_range = -f64::from(f32::MAX)..=f64::from(f32::MAX);
    let resistance = bounded_argument(state, 1, resistance_range, "-3.402823e+38 to 3.402823e+38")?;
    let level = bounded_argument(state, 2, INT32, "-2147483648 to 2147483647")?;
    Ok((resistance as f32, level as i32))
}

/// INFERRED: the range texts after "outside of expected range".
#[cfg(modern_retail_api)]
fn bounded_argument(
    state: &LuaState,
    index: i32,
    range: std::ops::RangeInclusive<f64>,
    range_text: &str,
) -> LuaResult<f64> {
    const USAGE: &str = "Usage: local result = ResistancePercent(resistance, casterLevel)";
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    if matches!(value, Val::Nil) {
        return Err(runtime_error(USAGE));
    }
    let failure = |reason: String| runtime_error(format!("{USAGE} - {reason}"));
    let outside = || failure(format!("outside of expected range {range_text}"));
    let number = argument_number(state, value).ok_or_else(outside)?;
    if !number.is_finite() {
        return Err(failure("must be a finite number".into()));
    }
    if !range.contains(&number.trunc()) {
        return Err(outside());
    }
    Ok(number)
}
