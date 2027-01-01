use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AdvancementReadings {
    pub deactivatable_essence_milestones: BTreeSet<u32>,
    pub usable_essence_count: f64,
    pub profession_child_skill_line_id: f64,
    pub base_skill_line_recipe_ids: BTreeSet<u32>,
    pub trait_variations_by_system: BTreeMap<u32, f64>,
    pub soulbinds_with_installed_conduits: BTreeSet<u32>,
    pub garrison_talent_points_by_tree: BTreeMap<u32, f64>,
    pub gear_sequence_levels_by_keystone_level: BTreeMap<u32, f64>,
    pub illusion_eligible_appearance_ids: BTreeSet<u32>,
}
