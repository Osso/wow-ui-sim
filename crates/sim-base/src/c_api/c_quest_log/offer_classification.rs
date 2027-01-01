#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct QuestOfferClassification {
    pub quest_type: Option<i32>,
    pub trivial: bool,
    pub ignores_account_completed_filtering: bool,
    pub contains_first_time_rep_bonus: bool,
    pub display_time_remaining: bool,
    pub from_adventure_map: bool,
    pub auto_accept: bool,
    pub from_area_trigger: bool,
    pub portrait_display_id: u32,
    pub portrait_text: String,
    pub portrait_name: String,
    pub portrait_mount: Option<u32>,
    pub portrait_model_scene_id: Option<u32>,
}
