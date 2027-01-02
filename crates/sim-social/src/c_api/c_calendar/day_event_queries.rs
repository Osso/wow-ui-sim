//! Queries over empty-default, host-supplied Calendar day records.

use super::{civil, count_pending_calendar_invites, day_event_projection::push_day_event};
use crate::c_api::helpers::validate_supplied_relation_id;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub fn query_first_pending_invite(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local firstPendingInvite = C_Calendar.GetFirstPendingInvite(offsetMonths, monthDay)";
    let offset = civil::numeric_argument(state, 1)?
        .filter(|n| n.is_finite() && *n >= f64::from(i32::MIN) && *n <= f64::from(i32::MAX))
        .ok_or_else(|| usage_error(state, 1, USAGE))? as i32;
    let day = civil::numeric_argument(state, 2)?
        .filter(|n| n.is_finite() && *n >= 0.0 && *n <= f64::from(u32::MAX))
        .ok_or_else(|| usage_error(state, 2, USAGE))? as u32;
    let position = first_pending_position(&*borrow_state(state)?, offset, day);
    state.push(position.map_or(Val::Nil, |index| Val::Num((index + 1) as f64)));
    Ok(1)
}

/// Zero-based row of the day's first pending invite, within the adjacent months.
pub(crate) fn first_pending_position(host: &SimState, offset: i32, day: u32) -> Option<usize> {
    let shown = host.calendar_displayed_month;
    let month = i64::from(shown.year) * 12 + i64::from(shown.month) - 1 + i64::from(offset);
    let year = month.div_euclid(12) as i32;
    let month = (month.rem_euclid(12) + 1) as u8;
    if !(-1..=1).contains(&offset) || day == 0 || day > u32::from(civil::days_in_month(year, month))
    {
        return None;
    }
    host.calendar_day_events
        .get(&(offset, day))
        .and_then(|rows| rows.iter().position(|row| row.has_pending_invite))
}

pub fn query_num_pending_invites(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let host = borrow_state(state)?;
        count_pending_calendar_invites(&host.calendar_day_events)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn query_num_day_events(state: &mut LuaState) -> LuaResult<u32> {
    let [offset, day] =
        read_required_numbers(state, "GetNumDayEvents", ["monthOffset", "monthDay"])?;
    let count = match represented_day_key(offset, day)? {
        Some(key) => borrow_state(state)?
            .calendar_day_events
            .get(&key)
            .map_or(0, Vec::len),
        None => 0,
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn query_day_event(state: &mut LuaState) -> LuaResult<u32> {
    let [offset, day, position] = read_day_event_selectors(state)?;
    let key = represented_day_key(offset, day)?;
    let index = represented_position(position);
    // End the host-state borrow before any Lua table/string allocation.
    let record = match (key, index) {
        (Some(key), Some(index)) => {
            let host = borrow_state(state)?;
            host.calendar_day_events
                .get(&key)
                .and_then(|rows| rows.get(index))
                .cloned()
        }
        _ => None,
    };
    push_day_event(state, record);
    Ok(1)
}

fn read_day_event_selectors(state: &LuaState) -> LuaResult<[f64; 3]> {
    let values = authenticate_arguments(state)?;
    let names = ["monthOffset", "monthDay", "index"];
    // INFERRED (R88h237): stock Retail links supply all three fields as decimal
    // strings. Do not relax the existing strict form for mixed inputs or counts.
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
        && values.iter().all(|value| matches!(value, Val::Str(_)))
    {
        return parse_link_selectors(state, values, names);
    }
    validate_numbers(values, "GetDayEvent", names)
}

fn parse_link_selectors(
    state: &LuaState,
    values: [Val; 3],
    names: [&str; 3],
) -> LuaResult<[f64; 3]> {
    let mut numbers = [0.0; 3];
    for ((value, name), number) in values.into_iter().zip(names).zip(numbers.iter_mut()) {
        let parsed = val_to_string(state, value).and_then(|text| text.parse::<i64>().ok());
        *number = parsed.ok_or_else(|| selector_type_error("GetDayEvent", name))? as f64;
    }
    Ok(numbers)
}

fn read_required_numbers<const N: usize>(
    state: &LuaState,
    method: &str,
    names: [&str; N],
) -> LuaResult<[f64; N]> {
    validate_numbers(authenticate_arguments(state)?, method, names)
}

fn authenticate_arguments<const N: usize>(state: &LuaState) -> LuaResult<[Val; N]> {
    let mut values = [Val::Nil; N];
    // Authenticate every required slot before validating even the first type.
    for (index, value) in values.iter_mut().enumerate() {
        *value = stack_val(state, index as i32 + 1);
        #[cfg(feature = "retail-12-1-0")]
        {
            *value = rilua::table_security::unwrap_secret(state, *value)?;
        }
    }
    Ok(values)
}

fn validate_numbers<const N: usize>(
    values: [Val; N],
    method: &str,
    names: [&str; N],
) -> LuaResult<[f64; N]> {
    let mut numbers = [0.0; N];
    for ((value, name), number) in values.into_iter().zip(names).zip(numbers.iter_mut()) {
        let Val::Num(value) = value else {
            return Err(selector_type_error(method, name));
        };
        *number = value;
    }
    Ok(numbers)
}

fn selector_type_error(method: &str, name: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("C_Calendar.{method}: {name} must be a number"))
}

fn represented_day_key(offset: f64, day: f64) -> LuaResult<Option<(i32, u32)>> {
    let offset = validate_supplied_relation_id(
        Val::Num(offset),
        "C_Calendar: monthOffset must be a number",
    )?;
    let day_in_range = (0.0..=f64::from(u32::MAX)).contains(&day);
    let day_is_integer = day.is_finite() && day.fract() == 0.0;
    let day = (day_is_integer && day_in_range).then(|| day as u32);
    Ok(offset.zip(day))
}

fn represented_position(position: f64) -> Option<usize> {
    let is_integer = position.is_finite() && position.fract() == 0.0;
    // usize::MAX rounds upward on 64-bit hosts; reject that rounded boundary.
    let in_range = position >= 1.0 && position < usize::MAX as f64;
    (is_integer && in_range).then(|| position as usize - 1)
}
