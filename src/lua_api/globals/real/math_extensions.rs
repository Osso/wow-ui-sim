//! Native `math` extensions published by retail 12.1.5.
//!
//! `Blizzard_SharedXMLBase/MathUtil.lua` aliases these functions directly, so
//! they must be registered before Blizzard source loads.

use super::stdlib_arguments::{coerce_number, detailed_usage_error, optional_int32, usage_error};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{call_function_state, table_get};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

// R88y.y2 verifies the ordinary alias to the base math.random handler on Retail; its later replacement stays unknown. Evidence: pr46-49-decomp-answers.md, sections R88y.y2.
// Clean-room 374 verifies the name on PTR, Forever and Mists; Era and Anniversary follow Mists. The same handler there is INFERRED.
pub(crate) fn register_fast_random_alias(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let math = math_table(state)?;
    let random = table_get(state, Val::Table(math), "random");
    if !matches!(random, Val::Function(_)) {
        return Err(runtime_error("base math.random handler is unavailable"));
    }
    table_set_rust_fn_static(
        state,
        state.global,
        "fastrandom",
        rilua::stdlib::math::math_random,
    )?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let math = math_table(state)?;
    table_set_rust_fn_static(state, math, "clamp", clamp)?;
    table_set_rust_fn_static(state, math, "isfinite", is_finite)?;
    table_set_rust_fn_static(state, math, "isinf", is_infinite)?;
    table_set_rust_fn_static(state, math, "isnan", is_nan)?;
    table_set_rust_fn_static(state, math, "lerp", lerp)?;
    table_set_rust_fn_static(state, math, "normalize", normalize)?;
    table_set_rust_fn_static(state, math, "remap", remap)?;
    table_set_rust_fn_static(state, math, "round", round)?;
    table_set_rust_fn_static(state, math, "saturate", saturate)?;
    table_set_rust_fn_static(state, math, "sign", sign)?;
    table_set_rust_fn_static(state, math, "wrap", wrap)?;
    Ok(())
}

fn math_table(
    state: &mut LuaState,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    let math_key = state.gc.intern_string_static(b"math");
    let Some(global) = state.gc.tables.get(state.global) else {
        return Err(runtime_error("global table has been collected"));
    };
    let Val::Table(math) = global.get_str(math_key, &state.gc.string_arena) else {
        return Err(runtime_error("math table is unavailable"));
    };
    Ok(math)
}

/// An index below `count`, from the Lua function `math.random`. `None` without candidates.
pub(crate) fn random_index(state: &mut LuaState, count: usize) -> LuaResult<Option<usize>> {
    if count == 0 {
        return Ok(None);
    }
    let math = math_table(state)?;
    let random = table_get(state, Val::Table(math), "random");
    let result = call_function_state(state, random, &[Val::Num(count as f64)])?;
    let Val::Num(number) = result else {
        return Ok(None);
    };
    Ok(Some((number as usize).saturating_sub(1)))
}

fn number(state: &LuaState, index: i32, usage: &str) -> LuaResult<f64> {
    match stack_val(state, index) {
        Val::Num(value) => Ok(value),
        _ => Err(usage_error(state, index, usage)),
    }
}

fn range_number(state: &LuaState, index: i32, usage: &str) -> LuaResult<f64> {
    let number = coerce_number(state, stack_val(state, index));
    // Forever's finitenumber rejects non-finite values; Retail's nominalfinitenumber does not.
    number
        .filter(|value| ACTIVE != ClientProfile::WowForever || value.is_finite())
        .ok_or_else(|| detailed_usage_error(state, index, "must be a finite number", usage))
}

fn checked_range(minimum: f64, maximum: f64) -> LuaResult<()> {
    if minimum > maximum {
        return Err(runtime_error("minimum must not exceed maximum"));
    }
    Ok(())
}

fn clamp(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local clampedValue = math.clamp(value, minimum, maximum)";
    let value = number(state, 1, USAGE)?;
    let minimum = number(state, 2, USAGE)?;
    let maximum = number(state, 3, USAGE)?;
    if ACTIVE == ClientProfile::Ptr {
        checked_range(minimum, maximum)?;
        state.push(Val::Num(value.max(minimum).min(maximum)));
        return Ok(1);
    }
    let lower_bounded = if value < minimum { minimum } else { value };
    let result = if lower_bounded > maximum {
        maximum
    } else {
        lower_bounded
    };
    state.push(Val::Num(result));
    Ok(1)
}

fn is_finite(state: &mut LuaState) -> LuaResult<u32> {
    let value = number(state, 1, "Usage: local finite = math.isfinite(value)")?;
    state.push(Val::Bool(value.is_finite()));
    Ok(1)
}

fn is_infinite(state: &mut LuaState) -> LuaResult<u32> {
    let value = number(state, 1, "Usage: local infinite = math.isinf(value)")?;
    state.push(Val::Bool(value.is_infinite()));
    Ok(1)
}

fn is_nan(state: &mut LuaState) -> LuaResult<u32> {
    let value = number(state, 1, "Usage: local nan = math.isnan(value)")?;
    state.push(Val::Bool(value.is_nan()));
    Ok(1)
}

fn lerp(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local interpolatedValue = math.lerp(startValue, endValue, amount)";
    let start = number(state, 1, USAGE)?;
    let end = number(state, 2, USAGE)?;
    let amount = number(state, 3, USAGE)?;
    state.push(Val::Num(start + (end - start) * amount));
    Ok(1)
}

fn normalize(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local normalizedValue = math.normalize(value, minimum, maximum)";
    let value = number(state, 1, USAGE)?;
    let minimum = number(state, 2, USAGE)?;
    let maximum = number(state, 3, USAGE)?;
    state.push(Val::Num((value - minimum) / (maximum - minimum)));
    Ok(1)
}

fn remap(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local remappedValue = math.remap(value, sourceMinimum, sourceMaximum, destinationMinimum, destinationMaximum)";
    let value = number(state, 1, USAGE)?;
    let source_minimum = number(state, 2, USAGE)?;
    let source_maximum = number(state, 3, USAGE)?;
    let destination_minimum = number(state, 4, USAGE)?;
    let destination_maximum = number(state, 5, USAGE)?;
    let amount = (value - source_minimum) / (source_maximum - source_minimum);
    state.push(Val::Num(
        destination_minimum + (destination_maximum - destination_minimum) * amount,
    ));
    Ok(1)
}

fn round(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local roundedValue = math.round(value [, decimalPlaces])";
    let value = number(state, 1, USAGE)?;
    let decimal_places = optional_int32(state, 2, 0.0, USAGE)?;
    let scale = 10.0_f64.powf(decimal_places);
    let scaled = value * scale;
    let rounded = if scaled.is_sign_negative() {
        (scaled - 0.5).ceil()
    } else {
        (scaled + 0.5).floor()
    };
    state.push(Val::Num(rounded / scale));
    Ok(1)
}

fn saturate(state: &mut LuaState) -> LuaResult<u32> {
    let value = number(
        state,
        1,
        "Usage: local saturatedValue = math.saturate(value)",
    )?;
    state.push(Val::Num(value.max(0.0).min(1.0)));
    Ok(1)
}

fn sign(state: &mut LuaState) -> LuaResult<u32> {
    let value = range_number(state, 1, "Usage: local sign = math.sign(value)")?;
    let sign = if value > 0.0 {
        1.0
    } else if value < 0.0 {
        -1.0
    } else {
        0.0
    };
    state.push(Val::Num(sign));
    Ok(1)
}

fn wrap(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local wrapped = math.wrap(value, minimum, maximum)";
    let value = range_number(state, 1, USAGE)?;
    let minimum = range_number(state, 2, USAGE)?;
    let maximum = range_number(state, 3, USAGE)?;
    checked_range(minimum, maximum)?;
    if minimum == maximum {
        state.push(Val::Num(minimum));
        return Ok(1);
    }

    let range = maximum - minimum;
    state.push(Val::Num((value - minimum).rem_euclid(range) + minimum));
    Ok(1)
}

#[cfg(all(test, modern_retail_api))]
mod tests;
