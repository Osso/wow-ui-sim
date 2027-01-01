use std::time::Duration;

/// One timer supplied for the quest-timer consumers.
#[derive(Debug, Clone)]
pub struct QuestTimer {
    pub quest_id: i32,
    pub initial_seconds: f64,
    pub supplied_at: Duration,
}
