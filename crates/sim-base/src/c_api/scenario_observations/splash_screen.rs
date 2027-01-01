use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SplashInfo {
    texture_kit: String,
    min_display_char_level: u32,
    min_quest_display_level: u32,
    #[serde(rename = "soundKitID")]
    sound_kit_id: u32,
    #[serde(rename = "allianceQuestID")]
    alliance_quest_id: Option<u32>,
    #[serde(rename = "hordeQuestID")]
    horde_quest_id: Option<u32>,
    header: String,
    top_left_feature_title: String,
    top_left_feature_desc: String,
    bottom_left_feature_title: String,
    bottom_left_feature_desc: String,
    right_feature_title: String,
    right_feature_desc: String,
    should_show_quest: bool,
    screen_type: u32,
    pub game_menu_request: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SplashState {
    pub can_view: bool,
    pub info: Option<SplashInfo>,
    #[serde(skip)]
    pub activity: SplashActivity,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplashActivity {
    pub acknowledged: u32,
    pub closed: u32,
    pub action_launched: u32,
}
