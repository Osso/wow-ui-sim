#[derive(Clone, Debug)]
pub struct BehavioralMessagingReceipt {
    pub db_id: u32,
    pub open_time_seconds: f64,
    pub read_time_seconds: f64,
}
