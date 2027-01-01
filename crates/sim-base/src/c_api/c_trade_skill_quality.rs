use std::collections::HashMap;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CraftingQualityInfo {
    pub quality: u32,
    pub icon: String,
    pub icon_small: String,
    pub icon_inventory: String,
    pub icon_mixed: String,
    pub icon_appear: String,
    pub icon_dissolve: String,
    pub bar_fill: String,
    pub bar_background: String,
    pub bar_background_cap: String,
    pub bar_highlight: String,
    pub icon_chat: String,
    pub icon_quest_objective: String,
}

#[derive(Debug, Default)]
pub struct RecipeQualityInputs {
    pub item_quality: HashMap<(u32, u32), CraftingQualityInfo>,
    pub reagent_item_quality: HashMap<u32, CraftingQualityInfo>,
    pub reagent_links: HashMap<(u32, u32, u32), String>,
}
