/// Host supplies the clock and offset independently of the displayed calendar.
#[derive(Debug, Default, Clone, Copy)]
pub struct DateAndTimeObservation {
    pub server_time_local: i64,
    pub epoch_offset_minutes: i64,
}
