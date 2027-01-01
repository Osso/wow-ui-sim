//! Supplied owned-item upgrade previews and free bag-item preview transitions.
use super::item_location::ItemSlot;
use super::item_spell::item_equip::find_identity_slot;
use crate::lua_api::state::SimState;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpgradePreview {
    pub info: serde_json::Value,
    pub current_item_level: u32,
    pub is_pvp_item_level: bool,
    #[serde(default)]
    pub is_bound: bool,
    #[serde(default)]
    pub effects: Vec<(String, Option<String>)>,
    #[serde(default)]
    pub pvp_levels: Option<(u32, u32)>,
}

#[derive(Default)]
pub struct ItemUpgradePreviews {
    pub supplied: HashMap<u32, UpgradePreview>,
    pub advanced: HashMap<u64, UpgradePreview>,
    pub selected: Option<u64>,
}

// VERIFIED (R88h201, Retail 70688): level, link and tooltip resolve the same
// selected instance. Simulator identity remains stable when an item moves.
pub fn selected_slot(sim: &SimState) -> Option<ItemSlot> {
    find_identity_slot(sim, sim.item_upgrade_previews.selected?)
}

pub fn owned_level_by_identity(sim: &SimState, identity: Option<u64>) -> Option<u32> {
    let preview = sim.item_upgrade_previews.advanced.get(&identity?)?;
    Some(preview.current_item_level)
}
