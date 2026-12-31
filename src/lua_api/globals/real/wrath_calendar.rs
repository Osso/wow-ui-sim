//! Native 12340 Calendar event labels, guild invite defaults and month views.
//!
//! The month, selection and day-record views read the `C_Calendar` model and
//! return the value lists that Wrath `Blizzard_Calendar.lua` unpacks.
use crate::c_api::c_calendar;
use crate::c_api::c_calendar::day_event_record::CalendarDayEventRecord as DayEvent;
use crate::lua_api::methods::{borrow_state, create_string, table_get};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CalendarEventGetTypes", event_types)?;
    LuaApiMut::register_function(lua, "CalendarEventGetRepeatOptions", repeat_options)?;
    LuaApiMut::register_function(lua, "CalendarCanSendInvite", can_send_invite)?;
    LuaApiMut::register_function(lua, "CalendarDefaultGuildFilter", default_guild_filter)?;
    register_views(lua)?;
    c_calendar::register_wrath_editor(lua)
}

fn register_views(lua: &mut rilua::Lua) -> LuaResult<()> {
    let views: [(&str, fn(&mut LuaState) -> LuaResult<u32>); 15] = [
        ("OpenCalendar", c_calendar::open_calendar),
        ("CalendarSetAbsMonth", c_calendar::set_abs_month),
        ("CalendarSetMonth", c_calendar::set_month),
        ("CalendarGetDate", today),
        ("CalendarGetMonth", month),
        ("CalendarGetMinDate", min_date),
        ("CalendarGetMaxCreateDate", max_create_date),
        ("CalendarGetNumDayEvents", c_calendar::query_num_day_events),
        ("CalendarGetDayEvent", day_event),
        (
            "CalendarGetNumPendingInvites",
            c_calendar::query_num_pending_invites,
        ),
        ("CalendarGetFirstPendingInvite", first_pending_invite),
        ("CalendarGetEventIndex", opened_event_index),
        ("CalendarContextGetEventIndex", context_event_index),
        ("CalendarCloseEvent", c_calendar::close_event),
        (
            "CalendarContextEventClipboard",
            c_calendar::clipboard_exists,
        ),
    ];
    for (name, function) in views {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

fn push_numbers(state: &mut LuaState, values: &[f64]) -> LuaResult<u32> {
    for value in values {
        state.push(Val::Num(*value));
    }
    Ok(values.len() as u32)
}

/// month, year, number of days, weekday of the first day.
fn month(state: &mut LuaState) -> LuaResult<u32> {
    let offset = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i64;
    let shown = borrow_state(state)?.calendar_displayed_month;
    let total = i64::from(shown.year) * 12 + i64::from(shown.month) - 1 + offset;
    let year = total.div_euclid(12) as i32;
    let month = (total.rem_euclid(12) + 1) as u8;
    let values = [
        f64::from(month),
        f64::from(year),
        f64::from(c_calendar::civil::days_in_month(year, month)),
        f64::from(c_calendar::weekday(year, month, 1)),
    ];
    push_numbers(state, &values)
}

/// weekday, month, day, year.
fn push_date(state: &mut LuaState, [year, month, day]: [i32; 3]) -> LuaResult<u32> {
    let weekday = c_calendar::weekday(year, month as u8, day as u8);
    push_numbers(
        state,
        &[weekday.into(), month.into(), day.into(), year.into()],
    )
}

fn today(state: &mut LuaState) -> LuaResult<u32> {
    let now = borrow_state(state)?.calendar_now;
    push_date(state, [now.year, now.month.into(), now.day.into()])
}

fn min_date(state: &mut LuaState) -> LuaResult<u32> {
    push_date(state, c_calendar::EARLIEST_DATE)
}

fn max_create_date(state: &mut LuaState) -> LuaResult<u32> {
    let date = c_calendar::max_create_date(&*borrow_state(state)?);
    push_date(state, date)
}

/// One-based row of the day's first pending invite, or 0.
fn first_pending_invite(state: &mut LuaState) -> LuaResult<u32> {
    let offset = i32::from_stack(state, 1)?;
    let day = u32::from_stack(state, 2)?;
    let row = c_calendar::first_pending_position(&*borrow_state(state)?, offset, day);
    push_numbers(state, &[row.map_or(0.0, |index| (index + 1) as f64)])
}

fn opened_event_index(state: &mut LuaState) -> LuaResult<u32> {
    push_event_index(state, |host| host.calendar_opened_selection.as_ref())
}

fn context_event_index(state: &mut LuaState) -> LuaResult<u32> {
    push_event_index(state, |host| host.calendar_context_selection.as_ref())
}

/// month offset, day, one-based event row. INFERRED: zeros without a selection.
fn push_event_index(
    state: &mut LuaState,
    select: fn(&SimState) -> Option<&c_calendar::CalendarSelection>,
) -> LuaResult<u32> {
    let info = {
        let host = borrow_state(state)?;
        select(&host).and_then(|selection| c_calendar::resolve_selection(&host, selection))
    };
    let values = info.map_or([0.0; 3], |info| {
        [info.offset_months, info.month_day, info.event_index].map(f64::from)
    });
    push_numbers(state, &values)
}

/// title, hour, minute, calendar type, sequence type, event type, texture,
/// moderator status, invite status, inviter, difficulty, invite type, sequence
/// index, sequence length, difficulty name. Nothing for a row that does not exist.
fn day_event(state: &mut LuaState) -> LuaResult<u32> {
    let offset = i32::from_stack(state, 1)?;
    let day = u32::from_stack(state, 2)?;
    let index = u32::from_stack(state, 3)? as usize;
    let record = {
        let host = borrow_state(state)?;
        let rows = host.calendar_day_events.get(&(offset, day));
        index
            .checked_sub(1)
            .and_then(|index| rows?.get(index))
            .cloned()
    };
    let Some(record) = record else {
        return Ok(0);
    };
    push_event_start(state, &record);
    push_event_invite(state, &record);
    Ok(15)
}

fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

fn push_event_start(state: &mut LuaState, record: &DayEvent) {
    push_text(state, &record.title);
    state.push(Val::Num(record.start_time.hour));
    state.push(Val::Num(record.start_time.minute));
    push_text(state, &record.calendar_type);
    push_text(state, &record.sequence_type);
    state.push(Val::Num(record.event_type.into()));
    let texture = record.icon_texture.map(f64::from);
    state.push(texture.map_or(Val::Nil, Val::Num));
}

fn push_event_invite(state: &mut LuaState, record: &DayEvent) {
    push_text(state, &record.mod_status);
    state.push(Val::Num(record.invite_status.into()));
    push_text(state, &record.invited_by);
    state.push(Val::Num(record.difficulty));
    state.push(Val::Num(record.invite_type.into()));
    state.push(Val::Num(record.sequence_index.into()));
    state.push(Val::Num(record.num_sequence_days));
    push_text(state, &record.difficulty_name);
}

fn event_types(state: &mut LuaState) -> LuaResult<u32> {
    push_localized_labels(
        state,
        &[
            "CALENDAR_TYPE_RAID",
            "CALENDAR_TYPE_DUNGEON",
            "CALENDAR_TYPE_PVP",
            "CALENDAR_TYPE_MEETING",
            "CALENDAR_TYPE_OTHER",
        ],
    )
}

fn repeat_options(state: &mut LuaState) -> LuaResult<u32> {
    push_localized_labels(
        state,
        &[
            "CALENDAR_REPEAT_NEVER",
            "CALENDAR_REPEAT_WEEKLY",
            "CALENDAR_REPEAT_BIWEEKLY",
            "CALENDAR_REPEAT_MONTHLY",
        ],
    )
}

fn push_localized_labels(state: &mut LuaState, keys: &[&str]) -> LuaResult<u32> {
    for key in keys {
        let value = table_get(state, Val::Table(state.global), key);
        if !matches!(value, Val::Str(_)) {
            return Err(runtime_error(format!(
                "missing localized Calendar text: {key}"
            )));
        }
        state.push(value);
    }
    Ok(keys.len() as u32)
}

fn can_send_invite(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        let now_ms = sim.clock_elapsed().as_millis() as u64;
        sim.wrath_legacy.calendar.can_send_invite_at(now_ms)
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn default_guild_filter(state: &mut LuaState) -> LuaResult<u32> {
    let values = {
        let sim = borrow_state(state)?;
        let context = &sim.wrath_legacy.calendar;
        if context.player_present {
            let cap = [60.0, 70.0, 80.0]
                .get(context.account_expansion as usize)
                .copied()
                .ok_or_else(|| runtime_error("invalid Wrath account expansion"))?;
            [cap, cap, sim.world.guild_ranks.len() as f64]
        } else {
            [0.0; 3]
        }
    };
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(3)
}
