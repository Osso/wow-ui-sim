//! Best-guess invitation directory and draft invite actions.
use super::CalendarInviteRecord;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntry {
    pub invite: CalendarInviteRecord,
    pub club_id: Option<u64>,
    pub rank_order: u32,
}
