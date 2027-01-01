use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ClientCatalog {
    pub equipped_artifact_relic_slots: Vec<RelicSlot>,
    pub relic_item_level_increases: BTreeMap<u32, u32>,
    pub top_right_notch_region: NotchRegion,
    pub profession_spells: BTreeMap<u32, ProfessionSpells>,
    pub ranked_recipe_spells: BTreeMap<u32, u32>,
    pub gamepad_power: BTreeMap<u32, PowerLevel>,
    pub current_gamepad_power: PowerLevel,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelicSlot {
    pub unlocked: bool,
    pub info: Option<RelicInfo>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelicInfo {
    pub name: String,
    pub icon: u32,
    pub slot_type_name: String,
    pub link: String,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotchRegion {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ProfessionSpells {
    pub all: Vec<u32>,
    pub by_skill_line: BTreeMap<u32, Vec<u32>>,
}

// GamePadConstDocumentation.lua, GamePadPowerLevel enumeration, Retail and Forever.
#[derive(Debug, Default, Clone, Copy, serde::Deserialize)]
pub enum PowerLevel {
    Critical = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Wired = 4,
    #[default]
    Unknown = 5,
}
