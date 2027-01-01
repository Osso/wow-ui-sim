use std::collections::BTreeSet;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestObservation {
    pub content_push_quest_ids: BTreeSet<u32>,
    pub completion_toast_quest_ids: BTreeSet<u32>,
    pub invasion_quest_ids: BTreeSet<u32>,
    pub recently_replayed_quest_ids: BTreeSet<u32>,
    pub active_quest_units: BTreeSet<String>,
    pub normal_sort_campaign_ids: BTreeSet<u32>,
    pub delve_reward_eligible_units: BTreeSet<String>,
    pub pending_contribution_ids: BTreeSet<u32>,
    pub contributions_awaiting_reward_data: BTreeSet<u32>,
}
