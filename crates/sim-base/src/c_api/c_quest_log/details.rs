/// The record belongs to the quest ID, so it also covers an offer that is not in the log.
#[derive(Debug, Clone, Default)]
pub struct QuestDetails {
    /// Zero means that the quest suggests no group.
    pub suggested_group_size: u32,
    pub completion_text: Option<String>,
    pub waypoint_text: Option<String>,
    /// The objectives come one after the other.
    pub is_sequenced: bool,
    pub is_threat: bool,
    pub theme: Option<QuestTheme>,
}

/// `QuestTheme` of `QuestLogDocumentation.lua` without its optional map pin.
#[derive(Debug, Clone)]
pub struct QuestTheme {
    pub background: String,
    pub seal: String,
    pub signature: String,
    pub poi_icon: String,
}
