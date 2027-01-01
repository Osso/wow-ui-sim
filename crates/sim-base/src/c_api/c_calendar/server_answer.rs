//! The answer to an accepted Calendar request.
//!
//! INFERRED: the native completion is UNKNOWN (clean-room answer 664). Here each request succeeds at
//! the next timer pass: the day list changes, then the list event, the event that the stock window
//! waits for, and the end of the pending state. See `docs/specs/calendar-request-completion.md`.
use super::CalendarEditableAccess;
use super::submission_policy::DateParts;

/// An accepted request with its contents at the submission.
#[derive(Debug, Clone)]
pub enum CalendarRequest {
    Add(Box<CalendarEditableAccess>),
    Update(Box<CalendarEditableAccess>),
    Paste(DateParts),
    Remove(String),
}
