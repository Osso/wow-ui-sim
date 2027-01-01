//! Calendar comparison, civil arithmetic and supplied server-time observations.

pub mod civil_arithmetic;
pub(crate) use civil_arithmetic::DateAndTimeObservation;
const DEFAULT_RESET_WEEKDAY: u8 = 3;
const DEFAULT_RESET_HOUR: u8 = 7;

/// INFERRED (R88df): default regional reset schedule; hosts can supply the region's values.
#[derive(Debug, Clone, Copy)]
pub struct WeeklyResetSchedule {
    pub weekday: u8,
    pub hour: u8,
}

impl Default for WeeklyResetSchedule {
    fn default() -> Self {
        Self {
            weekday: DEFAULT_RESET_WEEKDAY,
            hour: DEFAULT_RESET_HOUR,
        }
    }
}
