use crate::client_profile::{ACTIVE, ClientProfile};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CalendarEventTypeDisplayInfo {
    pub display_string: String,
    pub event_type: i32,
}

/// INFERRED Forever defaults from the five original CalendarEventTypeNames.
/// CalendarConstantsDocumentation.lua:128–140 declares the enum values.
pub(crate) fn default_event_types() -> Vec<CalendarEventTypeDisplayInfo> {
    if ACTIVE != ClientProfile::WowForever {
        return Vec::new();
    }
    ["RAID", "DUNGEON", "PVP", "MEETING", "OTHER"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| CalendarEventTypeDisplayInfo {
            display_string: format!("CALENDAR_TYPE_{label}"),
            event_type: index as i32,
        })
        .collect()
}
