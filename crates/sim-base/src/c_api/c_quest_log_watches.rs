use crate::lua_api::sim_substates::QuestLogEntry;
use std::collections::HashMap;

/// Values declared by QuestLogDocumentation.lua.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum QuestWatchType {
    Automatic = 0,
    Manual = 1,
}

/// Preserve the existing ordinary seed once; later queries read explicit membership.
/// Manual seeding is user-approved for Retail/PTR, simulator policy, not native evidence.
pub fn seed_quest_watch_types(entries: &[QuestLogEntry]) -> HashMap<i32, QuestWatchType> {
    entries
        .iter()
        .filter(|entry| !entry.is_world_quest)
        .map(|entry| (entry.quest_id, QuestWatchType::Manual))
        .collect()
}
