//! Calendar views derived from supplied event and guild records.
use super::{
    civil,
    day_event_projection::publish_time,
    day_event_record::{CalendarDayEventRecord, CalendarTimeRecord},
    selection::resolve_selection,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table,
    table_set_static,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Details {
    pub(super) description: String,
    pub(super) creator: Option<String>,
    pub(super) repeat_option: i32,
    pub(super) max_size: u32,
    pub(super) texture_index: Option<u32>,
    pub(super) lockout_time: CalendarTimeRecord,
    pub(super) is_auto_approve: bool,
    pub(super) community_name: Option<String>,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, f) in [
        (
            "GetDefaultGuildFilter",
            guild_filter as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetEventInfo", event_info),
        ("GetGuildEventInfo", guild_info),
        ("GetNumGuildEvents", guild_count),
        ("GetMaxCreateDate", max_date),
        ("GetMinDate", min_date),
        ("OpenCalendar", open_calendar),
    ] {
        table_set_rust_fn_static(state, ns, name, f)?;
    }
    Ok(())
}

pub(super) fn supply_details(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let row = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetCalendarEventDetails: {e}")))?;
    borrow_state_mut(state)?
        .calendar_context_policy
        .event_details
        .insert(id, row);
    Ok(0)
}

fn guild_filter(state: &mut LuaState) -> LuaResult<u32> {
    let function = crate::c_api::global_val(state, "GetMaxLevelForLatestExpansion");
    let max = call_function_state(state, function, &[])?;
    let table = crate::lua_api::methods::create_table_with_fields(
        state,
        &[
            ("minLevel", Val::Num(1.0)),
            ("maxLevel", max),
            ("rank", Val::Num(1.0)),
        ],
    );
    state.push(table);
    Ok(1)
}

fn event_info(state: &mut LuaState) -> LuaResult<u32> {
    let record = selected_record(&*borrow_state(state)?);
    let Some((row, details)) = record else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    publish_event_fields(state, table, &row, &details);
    publish_time(state, table, "time", &row.start_time);
    publish_time(state, table, "lockoutTime", &details.lockout_time);
    Ok(1)
}

fn selected_record(
    host: &crate::lua_api::state::SimState,
) -> Option<(CalendarDayEventRecord, Details)> {
    host.calendar_opened_selection
        .as_ref()
        .and_then(|s| resolve_selection(host, s))
        .and_then(|info| {
            host.calendar_day_events
                .get(&(info.offset_months, info.month_day as u32))?
                .get(info.event_index as usize - 1)
        })
        .map(|row| {
            (
                row.clone(),
                host.calendar_context_policy
                    .event_details
                    .get(&row.event_id)
                    .cloned()
                    .unwrap_or_default(),
            )
        })
}

fn publish_event_fields(
    state: &mut LuaState,
    table: Val,
    row: &CalendarDayEventRecord,
    details: &Details,
) {
    publish_event_text(state, table, row, details);
    publish_event_values(state, table, row, details);
}

fn publish_event_text(
    state: &mut LuaState,
    table: Val,
    row: &CalendarDayEventRecord,
    details: &Details,
) {
    for (key, text) in [
        ("title", Some(row.title.as_str())),
        ("description", Some(details.description.as_str())),
        ("creator", details.creator.as_deref()),
        ("calendarType", Some(row.calendar_type.as_str())),
        ("communityName", details.community_name.as_deref()),
    ] {
        if let Some(text) = text {
            let value = create_string(state, text);
            table_set_static(state, table, key, value);
        }
    }
}

fn publish_event_values(
    state: &mut LuaState,
    table: Val,
    row: &CalendarDayEventRecord,
    details: &Details,
) {
    for (key, number) in [
        ("eventType", f64::from(row.event_type)),
        ("repeatOption", f64::from(details.repeat_option)),
        ("maxSize", f64::from(details.max_size)),
        ("inviteStatus", f64::from(row.invite_status)),
        ("inviteType", f64::from(row.invite_type)),
    ] {
        table_set_static(state, table, key, Val::Num(number));
    }
    if let Some(index) = details.texture_index {
        table_set_static(state, table, "textureIndex", Val::Num(f64::from(index)));
    }
    for (key, value) in [
        ("isLocked", row.is_locked),
        ("isAutoApprove", details.is_auto_approve),
        ("hasPendingInvite", row.has_pending_invite),
    ] {
        table_set_static(state, table, key, Val::Bool(value));
    }
}

fn guild_rows(
    host: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = &CalendarDayEventRecord> {
    host.calendar_club_events.iter().filter(|event| {
        matches!(
            event.calendar_type.as_str(),
            "GUILD_EVENT" | "GUILD_ANNOUNCEMENT"
        )
    })
}

fn guild_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = guild_rows(&*borrow_state(state)?).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn guild_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let row = {
        let host = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|index| guild_rows(&host).nth(index))
            .cloned()
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    publish_guild_fields(state, table, &row);
    Ok(1)
}

fn publish_guild_fields(state: &mut LuaState, table: Val, row: &CalendarDayEventRecord) {
    let time = &row.start_time;
    for (key, value) in [
        ("year", time.year),
        ("month", f64::from(time.month)),
        ("monthDay", f64::from(time.month_day)),
        ("weekday", f64::from(time.weekday)),
        ("hour", time.hour),
        ("minute", time.minute),
        ("eventType", f64::from(row.event_type)),
        ("texture", f64::from(row.icon_texture.unwrap_or_default())),
        ("inviteStatus", f64::from(row.invite_status)),
    ] {
        table_set_static(state, table, key, Val::Num(value));
    }
    for (key, text) in [
        ("eventID", row.event_id.as_str()),
        ("title", row.title.as_str()),
        ("calendarType", row.calendar_type.as_str()),
    ] {
        let value = create_string(state, text);
        table_set_static(state, table, key, value);
    }
    let club = super::club::club_id_value(state, super::club::parse_record_club_id(&row.club_id));
    table_set_static(state, table, "clubID", club);
}

fn min_date(state: &mut LuaState) -> LuaResult<u32> {
    // Same creation-window floor as submission_policy; current date can be later.
    let [year, month, day] = super::submission_policy::EARLIEST_DATE;
    push_date(state, year, month as u8, day as u8)
}
fn max_date(state: &mut LuaState) -> LuaResult<u32> {
    let [year, month, day] = max_create_date(&*borrow_state(state)?);
    push_date(state, year, month as u8, day as u8)
}
/// Year, month and day of the last date an event can be created on.
pub(crate) fn max_create_date(host: &crate::lua_api::state::SimState) -> [i32; 3] {
    let year = host.calendar_now.year + 1;
    let month = host.calendar_now.month;
    let last = [
        year,
        i32::from(month),
        i32::from(civil::days_in_month(year, month)),
    ];
    last.min(super::submission_policy::LATEST_DATE)
}
fn push_date(state: &mut LuaState, year: i32, month: u8, day: u8) -> LuaResult<u32> {
    let table = crate::lua_api::methods::create_table_with_fields(
        state,
        &[
            ("year", Val::Num(f64::from(year))),
            ("month", Val::Num(f64::from(month))),
            ("monthDay", Val::Num(f64::from(day))),
            (
                "weekday",
                Val::Num(f64::from(civil::weekday(year, month, day))),
            ),
            ("hour", Val::Num(0.0)),
            ("minute", Val::Num(0.0)),
        ],
    );
    state.push(table);
    Ok(1)
}
pub(crate) fn open_calendar(state: &mut LuaState) -> LuaResult<u32> {
    // The simulator's calendar cache is already local; opening delivers its current list.
    dispatch_event_now(state, "CALENDAR_UPDATE_EVENT_LIST", &[])?;
    Ok(0)
}
