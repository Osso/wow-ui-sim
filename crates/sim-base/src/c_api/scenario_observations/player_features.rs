#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PlayerFeatures {
    pub area_loot_allowed: bool,
    pub account_inventory_locked: bool,
    pub account_bank_enabled: bool,
    pub character_bank_enabled: bool,
    pub heroic_world_tier: bool,
    pub self_found_active: bool,
    pub viewable_bank_types: Vec<u32>,
    pub mentor_channel_id: u32,
}
