//! Host-supplied Calendar day records and synthetic event-index relations.
pub use sim_base::c_api::c_calendar::CalendarContextPolicy;
pub use sim_base::c_api::c_calendar::CalendarEditableAccess;
pub use sim_base::c_api::c_calendar::CalendarEventIndexInfo;
pub use sim_base::c_api::c_calendar::CalendarInviteRecord;
pub use sim_base::c_api::c_calendar::CalendarSelection;
pub use sim_base::c_api::c_calendar::CalendarTextureRecord;
pub use sim_base::c_api::c_calendar::DisplayedMonth;
pub mod attendance;
pub mod civil;
pub mod club;
pub mod club_event_queries;
pub mod club_events;
pub mod context_policy;
pub mod context_reads;
pub mod create_event;
mod day_event_projection;
pub mod day_event_queries;
pub mod day_event_record;
pub mod editable_access;
pub mod editable_date;
pub mod editable_flags;
pub mod editable_reads;
pub mod editable_texture;
pub mod editable_time;
pub mod editable_title;
pub mod editable_type;
pub mod event_submission;
pub mod event_types;
pub mod invite_directory;
pub mod selection;
pub mod server_answer;
pub mod submission_policy;
pub mod supplemental_reads;
pub mod view_info;
#[cfg(feature = "client-wrath")]
pub mod wrath_editor;

/// Model entry points that the Wrath `Calendar*` globals share with `C_Calendar`.
#[cfg(feature = "client-wrath")]
pub(crate) use {
    civil::{set_abs_month, set_month, weekday},
    context_reads::clipboard_exists,
    day_event_queries::{first_pending_position, query_num_day_events, query_num_pending_invites},
    selection::{close_event, resolve_selection},
    submission_policy::EARLIEST_DATE,
    supplemental_reads::{max_create_date, open_calendar},
};

use super::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, create_table, table_set};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;

const CALENDAR_STATUS_INVITED: i32 = 0;

/// INFERRED pending-count policy from R88ca; the aso native request is pending.
pub fn count_pending_calendar_invites(
    events: &HashMap<(i32, u32), Vec<day_event_record::CalendarDayEventRecord>>,
) -> usize {
    events
        .values()
        .flatten()
        .filter(|event| event.invite_status == CALENDAR_STATUS_INVITED)
        .count()
}

pub fn register_supplemental_surface(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    attendance::register(state, namespace)?;
    invite_directory::register(state, namespace)?;
    supplemental_reads::register(state, namespace)
}

pub fn register_calendar_day_event_queries(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Calendar")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetEventIndexInfo",
        query_event_index_info,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetNumDayEvents",
        day_event_queries::query_num_day_events,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetDayEvent",
        day_event_queries::query_day_event,
    )
}

fn read_query_arguments(state: &LuaState) -> LuaResult<(f64, Option<f64>, Option<f64>)> {
    let event_id = stack_val(state, 1);
    let month_offset = stack_val(state, 2);
    let month_day = stack_val(state, 3);
    // Authenticate every argument before any type validation or identity lookup.
    #[cfg(feature = "retail-12-1-0")]
    let (event_id, month_offset, month_day) = (
        rilua::table_security::unwrap_secret(state, event_id)?,
        rilua::table_security::unwrap_secret(state, month_offset)?,
        rilua::table_security::unwrap_secret(state, month_day)?,
    );
    let Val::Num(event_id) = event_id else {
        return Err(rilua::runtime_error(
            "C_Calendar.GetEventIndexInfo: eventID must be a number",
        ));
    };
    Ok((
        event_id,
        validate_optional_number(month_offset, "monthOffset")?,
        validate_optional_number(month_day, "monthDay")?,
    ))
}

fn validate_optional_number(value: Val, name: &str) -> LuaResult<Option<f64>> {
    match value {
        Val::Nil => Ok(None),
        Val::Num(number) => Ok(Some(number)),
        _ => Err(rilua::runtime_error(format!(
            "C_Calendar.GetEventIndexInfo: {name} must be a number or nil"
        ))),
    }
}

fn query_event_index_info(state: &mut LuaState) -> LuaResult<u32> {
    let (event_id, month_offset, month_day) = read_query_arguments(state)?;
    let in_range = (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&event_id);
    let represented = event_id.is_finite() && event_id.fract() == 0.0 && in_range;
    let record = if represented {
        borrow_state(state)?
            .calendar_event_indices
            .get(&(event_id as i32))
            .copied()
    } else {
        None
    };
    let record = record.filter(|info| {
        let offset_matches = month_offset.is_none_or(|n| n == f64::from(info.offset_months));
        let day_matches = month_day.is_none_or(|n| n == f64::from(info.month_day));
        offset_matches && day_matches
    });
    push_event_index_info(state, record);
    Ok(1)
}

fn push_event_index_info(state: &mut LuaState, record: Option<CalendarEventIndexInfo>) {
    let Some(info) = record else {
        state.push(Val::Nil);
        return;
    };
    let result = create_table(state);
    state.push(result);
    for (key, value) in [
        ("offsetMonths", info.offset_months),
        ("monthDay", info.month_day),
        ("eventIndex", info.event_index),
    ] {
        table_set(state, result, key, Val::Num(f64::from(value)));
    }
}
