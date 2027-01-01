/// INFERRED: an accepted local submission records the report and delivers the
/// documented synchronous result; there is no external report transport.
#[derive(Debug)]
pub struct SubmittedReport {
    pub report_type: u32,
    pub major_category: u32,
    pub minor_flags: u32,
    pub comment: String,
    pub target_guid: Option<String>,
    pub battle_net_id: Option<u32>,
    pub crafting_order_id: Option<String>,
}

#[derive(Debug, Default)]
pub struct MinorCategoryPolicy {
    pub categories: Vec<u32>,
    pub screenshot: bool,
}
