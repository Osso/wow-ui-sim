use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Difficulty {
    pub difficulty_id: u32,
    pub preview_reward_quest_id: u32,
}

#[derive(Debug)]
pub struct IslandsQueueState {
    pub max_group_size: u32,
    pub weekly_quest_id: Option<u32>,
    pub difficulties: Vec<Difficulty>,
    pub requested_rewards: Vec<u32>,
    pub queue_requests: Vec<u32>,
}

impl Default for IslandsQueueState {
    fn default() -> Self {
        // INFERRED scenario: historical Island Expeditions use three players;
        // the weekly rotation and real difficulty records remain unknown.
        Self {
            max_group_size: 3,
            weekly_quest_id: None,
            difficulties: Vec::new(),
            requested_rewards: Vec::new(),
            queue_requests: Vec::new(),
        }
    }
}
