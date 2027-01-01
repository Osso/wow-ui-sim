#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod callings;
pub mod campaign_headers;
pub mod details;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod offer_classification;
pub mod portrait;
pub mod quest_timer;

/// Map and categories highlighted by a quest. The default has no highlights.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestAdditionalHighlights {
    pub ui_map_id: i32,
    pub world_quests: bool,
    pub world_quests_elite: bool,
    pub dungeons: bool,
    pub treasures: bool,
}

/// R88e.2 log-entry flags, separate from quest-record or category inputs.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuestInfoEntryFlags {
    pub is_task: bool,
    pub is_bounty: bool,
}
