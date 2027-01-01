use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use super::units::DurationPart;
use crate::lua_api::methods::call_function_state;
use crate::lua_bridge::stack_val;

fn number(state: &mut LuaState, table: Val, index: i32) -> LuaResult<f64> {
    match state.gettable(table, Val::Num(f64::from(index)))? {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(runtime_error(
            "duration renderer expects finite numeric parts",
        )),
    }
}

pub fn integer(value: f64, minimum: i32, maximum: i32) -> LuaResult<i32> {
    let integral = value.fract() == 0.0;
    let in_range = value >= f64::from(minimum) && value <= f64::from(maximum);
    if !integral || !in_range {
        return Err(runtime_error(
            "duration renderer has an invalid interval or precision",
        ));
    }
    Ok(value as i32)
}

pub fn read_parts(state: &mut LuaState) -> LuaResult<Vec<DurationPart>> {
    let table @ Val::Table(reference) = stack_val(state, 1) else {
        return Err(runtime_error("duration renderer expects a parts table"));
    };
    let count = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("duration parts have been collected"))?
        .len(&state.gc.string_arena);
    if !(1..=4).contains(&count) {
        return Err(runtime_error(
            "duration renderer requires one to four parts",
        ));
    }
    (1..=count)
        .map(|index| {
            let part = state.gettable(table, Val::Num(index as f64))?;
            let value = number(state, part, 1)?;
            let unit = integer(number(state, part, 2)?, 0, 3)?;
            let fraction_digits = integer(number(state, part, 3)?, 0, 3)?;
            Ok(DurationPart {
                value,
                unit,
                fraction_digits,
            })
        })
        .collect()
}

pub fn current_locale(state: &mut LuaState) -> LuaResult<String> {
    let getter = crate::c_api::global_val(state, "GetLocale");
    let Val::Str(reference) = call_function_state(state, getter, &[])? else {
        return Err(runtime_error(
            "duration formatting requires a string GetLocale result",
        ));
    };
    let bytes = state
        .gc
        .string_arena
        .get(reference)
        .ok_or_else(|| runtime_error("duration locale has been collected"))?
        .data();
    crate::c_api::c_intl::parse_locale(bytes, "duration formatting")
        .map(|locale| locale.to_string())
}
