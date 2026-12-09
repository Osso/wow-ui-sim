//! Civil-time arithmetic and explicitly supplied clock observations.
use super::{
    DAYS_PER_400_YEARS, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE,
    UNIX_EPOCH_DAY_OFFSET, read_calendar_time, unix_timestamp, weekday_from_unix_day,
};
use crate::c_api::c_calendar::{CivilDateTime, civil::days_in_month};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table_with_fields};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const MICROSECONDS_PER_SECOND: i64 = 1_000_000;
const MAX_EXACT_LUA_INTEGER: f64 = 9_007_199_254_740_991.0;
const MINUTES_PER_DAY: i64 = SECONDS_PER_DAY / SECONDS_PER_MINUTE;

/// Host supplies the clock and offset independently of the displayed calendar.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct DateAndTimeObservation {
    server_time_local: i64,
    epoch_offset_minutes: i64,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetServerTimeLocal", server_time_local)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCalendarTimeFromEpoch",
        calendar_from_epoch,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "AdjustTimeByMonths", adjust_months)?;
    table_set_rust_fn_static(state, namespace, "AdjustTimeByDays", adjust_days)?;
    table_set_rust_fn_static(state, namespace, "AdjustTimeByMinutes", adjust_minutes)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetDateAndTimeObservation", set_observation)
}

fn integer_argument(state: &mut LuaState, index: i32, min: f64, max: f64) -> LuaResult<i64> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    let Val::Num(number) = value else {
        return Err(runtime_error(format!(
            "argument {index} must be an integer"
        )));
    };
    if !number.is_finite() || number.fract() != 0.0 || !(min..=max).contains(&number) {
        return Err(runtime_error(format!(
            "argument {index} must be an integer in {min}..={max}"
        )));
    }
    Ok(number as i64)
}

fn set_observation(state: &mut LuaState) -> LuaResult<u32> {
    let server_time_local = integer_argument(state, 1, 0.0, MAX_EXACT_LUA_INTEGER)?;
    let minutes = MINUTES_PER_DAY as f64;
    let epoch_offset_minutes = integer_argument(state, 2, -minutes, minutes)?;
    borrow_state_mut(state)?.date_and_time_observation = DateAndTimeObservation {
        server_time_local,
        epoch_offset_minutes,
    };
    Ok(0)
}

fn server_time_local(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .date_and_time_observation
        .server_time_local;
    state.push(Val::Num(value as f64));
    Ok(1)
}

fn calendar_from_epoch(state: &mut LuaState) -> LuaResult<u32> {
    let epoch = integer_argument(state, 1, 0.0, MAX_EXACT_LUA_INTEGER)?;
    let offset = borrow_state(state)?
        .date_and_time_observation
        .epoch_offset_minutes;
    let seconds = epoch / MICROSECONDS_PER_SECOND + offset * SECONDS_PER_MINUTE;
    push_calendar_time(state, seconds)
}

fn adjust_days(state: &mut LuaState) -> LuaResult<u32> {
    adjust_time(state, SECONDS_PER_DAY)
}

fn adjust_minutes(state: &mut LuaState) -> LuaResult<u32> {
    adjust_time(state, SECONDS_PER_MINUTE)
}

fn adjust_time(state: &mut LuaState, seconds_per_unit: i64) -> LuaResult<u32> {
    let date = read_civil_time(state)?;
    let delta = integer_argument(state, 2, f64::from(i32::MIN), f64::from(i32::MAX))?;
    let timestamp = unix_timestamp(date) + delta * seconds_per_unit;
    push_calendar_time(state, timestamp)
}

fn read_civil_time(state: &mut LuaState) -> LuaResult<CivilDateTime> {
    let date = read_calendar_time(state, 1)?;
    let valid_month = (1..=12).contains(&date.month);
    let valid_time = (0..=23).contains(&date.hour) && (0..=59).contains(&date.minute);
    if !valid_month || !valid_time {
        return Err(runtime_error("invalid CalendarTime"));
    }
    let month = date.month as u8;
    if !(1..=i32::from(days_in_month(date.year, month))).contains(&date.month_day) {
        return Err(runtime_error("invalid CalendarTime.monthDay"));
    }
    Ok(CivilDateTime {
        year: date.year,
        month,
        day: date.month_day as u8,
        hour: date.hour as u8,
        minute: date.minute as u8,
    })
}

// Inverse of unix_timestamp: March-based proleptic Gregorian 400-year eras.
fn date_from_unix_day(day: i64) -> LuaResult<(i32, u8, u8)> {
    let gregorian_day = day + UNIX_EPOCH_DAY_OFFSET;
    let era = gregorian_day.div_euclid(DAYS_PER_400_YEARS);
    let day_of_era = gregorian_day.rem_euclid(DAYS_PER_400_YEARS);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let month_day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    let year = era * 400 + year_of_era + i64::from(month <= 2);
    let year = i32::try_from(year).map_err(|_| runtime_error("CalendarTime.year out of range"))?;
    Ok((year, month as u8, month_day as u8))
}

fn push_calendar_time(state: &mut LuaState, timestamp: i64) -> LuaResult<u32> {
    let day = timestamp.div_euclid(SECONDS_PER_DAY);
    let seconds = timestamp.rem_euclid(SECONDS_PER_DAY);
    let (year, month, month_day) = date_from_unix_day(day)?;
    let hour = seconds / SECONDS_PER_HOUR;
    let minute = (seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE;
    let data = create_table_with_fields(
        state,
        &[
            ("year", Val::Num(f64::from(year))),
            ("month", Val::Num(f64::from(month))),
            ("monthDay", Val::Num(f64::from(month_day))),
            ("weekday", Val::Num(f64::from(weekday_from_unix_day(day)))),
            ("hour", Val::Num(hour as f64)),
            ("minute", Val::Num(minute as f64)),
        ],
    );
    state.push(data);
    Ok(1)
}

// DateAndTimeDocumentation.lua:43. INFERRED: clamp the day in the destination month.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn adjust_months(state: &mut LuaState) -> LuaResult<u32> {
    let mut date = read_civil_time(state)?;
    let delta = integer_argument(state, 2, f64::from(i32::MIN), f64::from(i32::MAX))?;
    let absolute_month = i64::from(date.year) * 12 + i64::from(date.month) - 1 + delta;
    date.year = i32::try_from(absolute_month.div_euclid(12))
        .map_err(|_| runtime_error("CalendarTime.year out of range"))?;
    date.month = (absolute_month.rem_euclid(12) + 1) as u8;
    date.day = date.day.min(days_in_month(date.year, date.month));
    push_calendar_time(state, unix_timestamp(date))
}
