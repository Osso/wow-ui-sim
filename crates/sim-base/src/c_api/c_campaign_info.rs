/// Host-supplied chapter metadata (INFERRED from WarCampaignDocumentation.lua).
#[derive(Debug, Clone)]
pub struct CampaignChapterInfo {
    pub name: String,
    pub description: String,
    pub reward_quest_id: i32,
}

/// Host-supplied cause of a stalled campaign.
#[derive(Debug, Clone)]
pub struct CampaignFailureReason {
    pub text: String,
    pub quest_id: Option<i32>,
    pub map_id: Option<i32>,
}
