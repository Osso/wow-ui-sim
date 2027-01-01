use serde::Deserialize;

use super::valid_position;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvasionDetails {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub atlas_name: String,
    #[serde(rename = "rewardQuestID")]
    pub reward_quest_id: Option<i32>,
    pub seconds_left: Option<u32>,
}

impl InvasionDetails {
    pub fn valid(&self) -> bool {
        valid_position(self.x, self.y)
            && !self.name.is_empty()
            && !self.atlas_name.is_empty()
            && self.reward_quest_id.is_none_or(|id| id > 0)
    }
}
