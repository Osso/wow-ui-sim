use super::server_answer::CalendarRequest;

/// Calendar year, one-based month and day; a negative component is unset.
pub type DateParts = [i32; 3];

pub enum Outcome {
    Ignore,
    Error(&'static str),
    Request(CalendarRequest),
}

/// WM41: target-month construction clamps to November 2004 through December 2030.
pub fn clamp_month_index(month_index: i64) -> i64 {
    month_index.clamp(2004 * 12 + 10, 2030 * 12 + 11)
}
