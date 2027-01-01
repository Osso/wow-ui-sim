use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CampaignHeader {
    pub id: i32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub ui_texture_kit: String,
    #[serde(default)]
    pub is_war_campaign: bool,
    #[serde(default)]
    pub uses_normal_quest_icons: bool,
    #[serde(default)]
    pub is_container_campaign: bool,
    #[serde(default)]
    pub sort_as_normal_quest: bool,
    #[serde(default)]
    pub hide_future_chapters: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CampaignHeaders {
    pub staged: Vec<CampaignHeader>,
    pub visible: Vec<CampaignHeader>,
}

impl CampaignHeaders {
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    pub fn find(&self, id: i32) -> Option<&CampaignHeader> {
        self.visible.iter().find(|row| row.id == id)
    }
}
