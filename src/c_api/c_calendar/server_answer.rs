//! The answer to an accepted Calendar request.
//!
//! INFERRED: the native completion is UNKNOWN (clean-room answer 664). Here each request succeeds at
//! the next timer pass: the day list changes, then the list event, the event that the stock window
//! waits for, and the end of the pending state. See `docs/specs/calendar-request-completion.md`.
use super::{
    CalendarEditableAccess, CalendarTextureRecord, civil, count_pending_calendar_invites,
    day_event_record::{CalendarDayEventRecord, CalendarTimeRecord},
    editable_access::local_player_guid,
    editable_reads::calendar_type_name,
    event_submission::event_parts,
    selection::month_number,
    submission_policy::{DateParts, DateTimeParts},
    supplemental_reads::Details,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const STATUS_CONFIRMED: i32 = 3;
const CREATOR_MARKER: u32 = 0x4;
const MAX_INVITES: u32 = 100;

/// An accepted request with its contents at the submission.
#[derive(Debug, Clone)]
pub enum CalendarRequest {
    Add(Box<CalendarEditableAccess>),
    Update(Box<CalendarEditableAccess>),
    Paste(DateParts),
    Remove(String),
}

/// The event that tells the stock window what became of its request.
enum Notice {
    NewEvent { is_copy: bool },
    CloseEvent,
}

pub(crate) fn deliver(state: &mut LuaState) -> LuaResult<()> {
    let (notice, invites_changed) = {
        let mut host = borrow_state_mut(state)?;
        let policy = &mut host.calendar_context_policy;
        let request = policy.request.take();
        // An error that ended the pending state also ended the request.
        let Some(request) = request.filter(|_| policy.action_pending) else {
            return Ok(());
        };
        let before = count_pending_calendar_invites(&host.calendar_day_events);
        let notice = complete(&mut host, request);
        host.calendar_context_policy.action_pending = false;
        let after = count_pending_calendar_invites(&host.calendar_day_events);
        (notice, before != after)
    };
    dispatch_event_now(state, "CALENDAR_UPDATE_EVENT_LIST", &[])?;
    if invites_changed {
        dispatch_event_now(state, "CALENDAR_UPDATE_PENDING_INVITES", &[])?;
    }
    match notice {
        Some(Notice::NewEvent { is_copy }) => {
            dispatch_event_now(state, "CALENDAR_NEW_EVENT", &[Val::Bool(is_copy)])?;
        }
        Some(Notice::CloseEvent) => dispatch_event_now(state, "CALENDAR_CLOSE_EVENT", &[])?,
        None => {}
    }
    dispatch_event_now(state, "CALENDAR_ACTION_PENDING", &[Val::Bool(false)])
}

fn complete(host: &mut SimState, request: CalendarRequest) -> Option<Notice> {
    match request {
        CalendarRequest::Add(event) => {
            let row = own_row(host, CalendarDayEventRecord::default());
            save(host, *event, row);
            Some(Notice::NewEvent { is_copy: false })
        }
        CalendarRequest::Update(event) => {
            let row = take_row(host, &event.event_id)?;
            save(host, *event, row);
            None
        }
        CalendarRequest::Paste(date) => {
            paste(host, date)?;
            Some(Notice::NewEvent { is_copy: true })
        }
        CalendarRequest::Remove(event_id) => remove(host, &event_id),
    }
}

/// `row` as an event that the local player makes now.
fn own_row(host: &SimState, mut row: CalendarDayEventRecord) -> CalendarDayEventRecord {
    row.event_id = unused_event_id(host);
    row.primary_identity = local_player_guid(host).unwrap_or_default();
    row.invite_role_markers = CREATOR_MARKER;
    row.mod_status = "CREATOR".into();
    row.invite_status = STATUS_CONFIRMED;
    row.has_pending_invite = false;
    row.invited_by = host.player.name.clone();
    row.num_sequence_days = 1.0;
    row
}

fn unused_event_id(host: &SimState) -> String {
    let used = |id: &String| {
        host.calendar_day_events
            .values()
            .flatten()
            .any(|row| row.event_id == *id)
    };
    (1_u64..)
        .map(|id| id.to_string())
        .find(|id| !used(id))
        .expect("fewer rows than numbers")
}

/// Store the edited record as the saved event of `row` and list the row on its day.
fn save(host: &mut SimState, mut event: CalendarEditableAccess, mut row: CalendarDayEventRecord) {
    event.event_id.clone_from(&row.event_id);
    event.is_new = false;
    event.dirty = false;
    let texture = texture_position(host, &event);
    row.category_flags = event.category_flags;
    row.calendar_type = calendar_type_name(event.category_flags).into();
    row.title = String::from_utf8_lossy(&event.title).into_owned();
    row.is_custom_title = true;
    row.event_type = i32::from(event.event_type);
    row.icon_texture = texture.map(|(_, texture)| texture.icon_texture);
    row.is_locked = event.locked;
    row.club_id = event.club_id.map_or_else(String::new, |id| id.to_string());
    let details = Details {
        description: String::from_utf8_lossy(&event.description).into_owned(),
        creator: Some(row.invited_by.clone()),
        max_size: MAX_INVITES,
        texture_index: texture.map(|(index, _)| index),
        is_auto_approve: event.auto_approve,
        community_name: community_name(host, &row.club_id),
        ..Default::default()
    };
    list_row(host, row, event_parts(&event));
    let policy = &mut host.calendar_context_policy;
    policy.event_details.insert(event.event_id.clone(), details);
    policy
        .saved_events
        .insert(event.event_id.clone(), event.clone());
    policy.editable = Some(event);
}

/// The one-based place of the event texture in the list of its type.
fn texture_position<'a>(
    host: &'a SimState,
    event: &CalendarEditableAccess,
) -> Option<(u32, &'a CalendarTextureRecord)> {
    let list = match event.event_type {
        0 => &host.calendar_texture_lists[0],
        1 | 5 => &host.calendar_texture_lists[1],
        _ => return None,
    };
    (1..)
        .zip(list)
        .find(|(_, texture)| Some(texture.id) == event.texture_id)
}

fn community_name(host: &SimState, club_id: &str) -> Option<String> {
    host.clubs
        .clubs
        .values()
        .find(|club| club.id == club_id)
        .map(|club| club.name.clone())
}

/// `parts` is complete: the submission checks refuse an event without a date or time.
fn list_row(
    host: &mut SimState,
    mut row: CalendarDayEventRecord,
    [year, month, day, hour, minute]: DateTimeParts,
) {
    row.start_time = CalendarTimeRecord {
        year: f64::from(year),
        month: month as u32,
        month_day: day as u32,
        weekday: u32::from(civil::weekday(year, month as u8, day as u8)),
        hour: f64::from(hour),
        minute: f64::from(minute),
    };
    row.end_time = row.start_time.clone();
    let shown = month_number(host.calendar_displayed_month);
    let offset = i64::from(year) * 12 + i64::from(month) - 1 - shown;
    host.calendar_day_events
        .entry((offset as i32, day as u32))
        .or_default()
        .push(row);
}

/// Remove the row of an event from its day.
fn take_row(host: &mut SimState, event_id: &str) -> Option<CalendarDayEventRecord> {
    host.calendar_day_events.values_mut().find_map(|rows| {
        let index = rows.iter().position(|row| row.event_id == event_id)?;
        Some(rows.remove(index))
    })
}

fn paste(host: &mut SimState, [year, month, day]: DateParts) -> Option<()> {
    let copied = host.calendar_clipboard.clone()?;
    let (hour, minute) = (
        copied.start_time.hour as i32,
        copied.start_time.minute as i32,
    );
    let saved = host
        .calendar_context_policy
        .saved_events
        .get(&copied.event_id)
        .cloned();
    let row = own_row(host, copied);
    if let Some(mut event) = saved {
        event.date = Some((month - 1, day - 1, year - 2000));
        let editable = host.calendar_context_policy.editable.take();
        save(host, event, row);
        host.calendar_context_policy.editable = editable;
    } else {
        list_row(host, row, [year, month, day, hour, minute]);
    }
    Some(())
}

fn remove(host: &mut SimState, event_id: &str) -> Option<Notice> {
    take_row(host, event_id);
    let policy = &mut host.calendar_context_policy;
    policy.saved_events.remove(event_id);
    policy.event_details.remove(event_id);
    policy
        .editable
        .take_if(|editable| editable.event_id == event_id);
    host.calendar_opened_selection
        .take_if(|opened| opened.event_id == event_id)
        .map(|_| Notice::CloseEvent)
}
