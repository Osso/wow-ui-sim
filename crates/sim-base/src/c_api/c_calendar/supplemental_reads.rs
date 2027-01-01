//! Calendar views derived from supplied event and guild records.
use super::day_event_record::CalendarTimeRecord;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Details {
    pub description: String,
    pub creator: Option<String>,
    pub repeat_option: i32,
    pub max_size: u32,
    pub texture_index: Option<u32>,
    pub lockout_time: CalendarTimeRecord,
    pub is_auto_approve: bool,
    pub community_name: Option<String>,
}
