pub mod civil;
pub mod day_event_record;
pub mod editable_access;
pub mod editable_reads;
pub mod event_types;
pub mod invite_directory;
pub mod server_answer;
pub mod submission_policy;
pub mod supplemental_reads;
use std::collections::HashMap;

/// Host-supplied civil time, independent of the displayed calendar month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl Default for CivilDateTime {
    fn default() -> Self {
        Self {
            year: 2026,
            month: 4,
            day: 14,
            hour: 12,
            minute: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayedMonth {
    pub year: i32,
    pub month: u8,
}

impl Default for DisplayedMonth {
    fn default() -> Self {
        let current = CivilDateTime::default();
        Self {
            year: current.year,
            month: current.month,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventIndexInfo {
    pub offset_months: i32,
    pub month_day: i32,
    pub event_index: i32,
}

/// Supplied inputs for context-menu policy decisions.
#[derive(Debug, Clone, Default)]
pub struct CalendarContextPolicy {
    pub action_pending: bool,
    /// The accepted request that waits for its answer.
    pub request: Option<server_answer::CalendarRequest>,
    /// The events that an answer stored, by event ID.
    pub saved_events: HashMap<String, CalendarEditableAccess>,
    /// Shared create/paste throttle timestamp in simulator ticks; 0 means none.
    pub last_submit_tick: u32,
    pub complaints_enabled: bool,
    pub complaint_policy: i32,
    pub guild_club_id: Option<u64>,
    pub guild_rank_rights: u32,
    pub edit_subsystem_available: bool,
    pub announcement_edit_allowed: bool,
    pub editable: Option<CalendarEditableAccess>,
    pub invite_directory: Vec<invite_directory::DirectoryEntry>,
    pub event_details: HashMap<String, supplemental_reads::Details>,
}

/// Access inputs from the separate being-edited event.
#[derive(Debug, Clone, Default)]
pub struct CalendarEditableAccess {
    pub event_id: String,
    pub category_flags: u32,
    pub associated_id: Option<u64>,
    pub creator_identity: String,
    pub title: Vec<u8>,
    pub description: Vec<u8>,
    pub date: Option<(i32, i32, i32)>,
    pub time: Option<(u32, u32)>,
    pub event_type: u8,
    pub texture_id: Option<u32>,
    pub auto_approve: bool,
    pub locked: bool,
    pub local_edit_credential: Option<u64>,
    pub dirty: bool,
    /// Set by local creation until a server response replaces the record.
    pub is_new: bool,
    pub selected_invite_id: Option<String>,
    pub invites: Vec<CalendarInviteRecord>,
    pub sort_criterion: String,
    pub sort_reverse: bool,
    /// None when no club ID is known; WM40 leaves the new record's initial value UNKNOWN.
    pub club_id: Option<u64>,
}

/// Host-supplied resolved texture metadata.
#[derive(Debug, Clone, Default)]
pub struct CalendarTextureRecord {
    pub id: u32,
    pub title: String,
    pub icon_texture: u32,
    pub expansion_level: i32,
    pub difficulty_id: i32,
    pub map_id: i32,
    pub is_lfr: bool,
}

/// Host-supplied invite data for a being-edited event.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CalendarInviteRecord {
    pub invite_id: String,
    pub name: Option<String>,
    pub level: f64,
    pub class_name: Option<String>,
    pub class_filename: Option<String>,
    pub invite_status: Option<i32>,
    pub mod_status: Option<String>,
    pub invite_is_mine: bool,
    pub invite_type: i32,
    pub notes: String,
    pub class_id: Option<i32>,
    pub guid: String,
    pub response_time: Option<day_event_record::CalendarTimeRecord>,
}

/// Selected event identity and absolute calendar month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarSelection {
    pub event_id: String,
    pub month: i64,
    pub month_day: u32,
}

pub(crate) fn seeded_event_indices() -> HashMap<i32, CalendarEventIndexInfo> {
    serde_json::from_str(include_str!(
        "../../../../data/project/calendar/demo-event-indices.json"
    ))
    .expect("failed to parse calendar event index fixture data/project/calendar/demo-event-indices.json")
}
