//! `ResistancePercent(resistance, casterLevel)`: the damage share that a resistance blocks.
//!
//! VERIFIED for Mists and Retail: the formula, in binary32, and the usage errors.
//! INFERRED for Era, Anniversary, PTR and Forever. See `docs/specs/resistance-percent.md`.

#[cfg(modern_retail_api)]
use crate::c_api::number_argument::{NumberKind, read_usage_number};
#[cfg(classic_client_api)]
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
#[cfg(classic_client_api)]
use crate::lua_bridge::stack_val;
#[cfg(classic_client_api)]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(classic_client_api)]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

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

#[cfg(classic_client_api)]
fn read_arguments(state: &LuaState) -> LuaResult<(f32, i32)> {
    const USAGE: &str = "Usage: ResistancePercent(resistance, casterLevel)";
    let number = |index| {
        coerce_number(state, stack_val(state, index))
            .ok_or_else(|| usage_error(state, index, USAGE))
    };
    let (resistance, level) = (number(1)?, number(2)?);
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&level.trunc()) {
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
    const USAGE: &str = "Usage: local result = ResistancePercent(resistance, casterLevel)";
    let resistance = read_usage_number(state, 1, NumberKind::Float, USAGE)?;
    let level = read_usage_number(state, 2, NumberKind::Int32, USAGE)?;
    Ok((resistance as f32, level as i32))
}
