#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Calling {
    #[serde(rename = "questID")]
    pub quest_id: u32,
    #[serde(rename = "factionID")]
    pub faction_id: u32,
    pub icon: u32,
    pub num_objectives: u32,
    pub turnin_requirement_text: Option<String>,
}
