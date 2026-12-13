//! Breakpoint and rendering policies are inferred from localization structure docs.
use rilua::{LuaResult, runtime_error};

#[derive(Clone, Debug)]
pub(super) struct Breakpoint {
    pub threshold: f64,
    pub abbreviation: String,
    pub significand: f64,
    pub fraction: f64,
    pub global: bool,
    pub secret: bool,
}

pub(super) fn validate_number(number: f64) -> LuaResult<f64> {
    if number.is_finite() && number > 0.0 && (number == 1.0 || number % 10.0 == 0.0) {
        Ok(number)
    } else {
        Err(runtime_error(
            "abbreviation breakpoint/divisors must be positive finite multiples of ten (or one)",
        ))
    }
}

pub(super) fn sort_breakpoints(mut rows: Vec<Breakpoint>) -> LuaResult<Vec<Breakpoint>> {
    rows.sort_by(|left, right| left.threshold.total_cmp(&right.threshold));
    if rows
        .windows(2)
        .any(|pair| pair[0].threshold == pair[1].threshold)
    {
        return Err(runtime_error(
            "duplicate abbreviation breakpoints are unsupported",
        ));
    }
    Ok(rows)
}
