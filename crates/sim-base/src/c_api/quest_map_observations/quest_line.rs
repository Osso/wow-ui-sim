use serde::Deserialize;

use super::valid_position;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestLine {
    #[serde(rename = "questIDs")]
    pub quest_ids: Vec<i32>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub complete: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestLineOffer {
    #[serde(rename = "mapID")]
    pub map_id: i32,
    #[serde(rename = "questID")]
    pub quest_id: i32,
    #[serde(rename = "questLineID")]
    pub quest_line_id: i32,
    pub quest_name: String,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub account_completed: bool,
    #[serde(default)]
    pub force_visible: bool,
    #[serde(default)]
    pub ignore_account_filter: bool,
    #[serde(default)]
    pub presentation: OfferPresentation,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct OfferPresentation {
    pub hidden: bool,
    pub legendary: bool,
    pub local_story: bool,
    pub daily: bool,
    pub campaign: bool,
    pub important: bool,
    pub combat_ally: bool,
    pub meta: bool,
    pub displayable: bool,
    pub floor_location: Option<i32>,
}

impl QuestLineOffer {
    pub fn valid(&self) -> bool {
        self.map_id > 0
            && self.quest_id > 0
            && self.quest_line_id > 0
            && self
                .presentation
                .floor_location
                .is_none_or(|floor| (0..=2).contains(&floor))
            && valid_position(self.x, self.y)
    }
}
