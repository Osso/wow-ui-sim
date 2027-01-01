//! Context-menu copy, paste and removal requests (Retail 70688 WM41-A).
//!
//! An accepted request only marks the action pending; `server_answer` completes it.
use super::civil::days_in_month;
use super::editable_access::local_player_guid;
use super::server_answer::CalendarRequest;
use super::submission_policy::DateParts;
use super::submission_policy::Outcome;
use super::submission_policy::clamp_month_index;
use crate::lua_api::state::SimState;

/// The displayed month plus the offset; the simulator's displayed month is always
/// initialized, so the current-time fallback does not arise.
pub fn paste_target(host: &SimState, offset: i32, day: u32) -> Option<DateParts> {
    let shown = host.calendar_displayed_month;
    let index = clamp_month_index(
        i64::from(shown.year) * 12 + i64::from(shown.month) - 1 + i64::from(offset),
    );
    let year = index.div_euclid(12) as i32;
    let month = (index.rem_euclid(12) + 1) as u8;
    (1..=u32::from(days_in_month(year, month)))
        .contains(&day)
        .then_some([year, i32::from(month), day as i32])
}

pub fn own_invite_outcome(host: &SimState) -> Outcome {
    let policy = &host.calendar_context_policy;
    let Some(event) = policy.editable.as_ref() else {
        return Outcome::Ignore;
    };
    if event.is_new || policy.action_pending {
        return Outcome::Ignore;
    }
    let player = local_player_guid(host);
    let own = event
        .invites
        .iter()
        .find(|invite| player.as_deref() == Some(invite.guid.as_str()));
    match own {
        None => Outcome::Ignore,
        Some(invite) if invite.mod_status.as_deref() == Some("CREATOR") => {
            Outcome::Error("CALENDAR_ERROR_DELETE_CREATOR_FAILED")
        }
        Some(_) => Outcome::Request(CalendarRequest::Remove(event.event_id.clone())),
    }
}
