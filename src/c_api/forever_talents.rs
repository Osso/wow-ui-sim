//! EMULATED character inputs for WM90's ordinary seven-by-three talent grid.
//! No populated Forever 70707 database export is available. Callers supply rows
//! in provider order through WowLuaEnv::state(); these are not Retail fixtures.

use std::collections::{HashMap, HashSet};

#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub mod catalog;
#[cfg(feature = "client-wowforever")]
pub mod specializations;
#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub(crate) mod spell_catalog;
mod query;
pub(crate) use query::get_talent_info;

// Pinned LegacyConstantsDocumentation.lua and TraitTreeXTraitCurrency.csv.
pub(crate) const LEGACY_CURRENCY: u32 = 4225;
pub(crate) const LEGACY_TREES: [u32; 3] = [1187, 1188, 1189];
const LEGACY_POINT_MAX: u32 = 16; // TraitCurrency.SourcedMax
pub(crate) const CLASS_CURRENCY: u32 = 3820;
const CLASS_POINT_MAX: u32 = 51; // TraitCurrency.SourcedMax

pub(crate) fn legacy_tree(tree_id: u32) -> bool {
    cfg!(feature = "client-wowforever") && LEGACY_TREES.contains(&tree_id)
}

// INFERRED R88h96: accepted challenge completion history supplies earned
// account points. The source descriptions declare their point awards.
fn earned_legacy_points(sim: &crate::lua_api::SimState) -> u32 {
    sim.world
        .earned_achievements
        .iter()
        .filter_map(|id| sim.achievements.get(id))
        .filter_map(|record| record.reward_text.strip_prefix("Earn "))
        .filter_map(|text| text.split_once(" Legacy Point"))
        .filter_map(|(quantity, _)| quantity.parse::<u32>().ok())
        .sum::<u32>()
        .min(LEGACY_POINT_MAX)
}

pub(crate) fn currency_budget(sim: &crate::lua_api::SimState, currency: u32) -> Option<u32> {
    if !cfg!(feature = "client-wowforever") {
        return None;
    }
    match currency {
        LEGACY_CURRENCY => Some(earned_legacy_points(sim)),
        // INFERRED Camelot progression: one point per level after level 9.
        CLASS_CURRENCY => {
            Some((sim.player.level.saturating_sub(9).max(0) as u32).min(CLASS_POINT_MAX))
        }
        _ => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct TalentRow {
    pub id: u32,
    pub class_id: i32,
    /// Database coordinates, zero-based.
    pub tier_id: u32,
    pub column_index: u32,
    pub spec_id: u32,
    pub spell_id: u32,
}

#[derive(Clone, Debug, Default)]
pub struct TalentGroup {
    pub spec_id: u32,
    pub selected_ids: HashSet<u32>,
    pub tier_mask: u32,
}

#[derive(Clone, Debug, Default)]
pub struct SpellIcons {
    /// Already resolved visual/difficulty row; provider selection is UNKNOWN.
    pub visual_icon: u32,
    pub misc_icon: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Inspection {
    pub guid: String,
    pub class_id: i32,
    pub groups: Vec<TalentGroup>,
    pub current_group: usize,
    /// Talent IDs extracted from enabled type-224 aura effects.
    pub aura_grants: HashSet<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct LevelAllowance {
    pub num_talents: u32,
    pub death_knight: u32,
    pub demon_hunter: u32,
}

/// WM99 loaded player configuration, in provider traversal order.
#[derive(Clone, Debug, Default)]
pub struct LoadedTraitConfig {
    pub id: i32,
    pub is_combat: bool,
    /// ActiveForSpec = 1; SecondarySpec = 8. Independent of active_config_id.
    pub combat_flags: u32,
}

#[derive(Clone, Debug, Default)]
pub struct ForeverTalentState {
    /// Explicit loaded configurations; an unseeded collection has no match.
    pub loaded_configs: Vec<LoadedTraitConfig>,
    pub group_display: crate::c_api::trait_group_display::GroupDisplayState,
    pub group_currency: crate::c_api::trait_group_currency::GroupCurrencyState,
    pub rows: Vec<TalentRow>,
    pub spell_names: HashMap<u32, String>,
    pub spell_icons: HashMap<u32, SpellIcons>,
    pub groups: Vec<TalentGroup>,
    /// Zero-based character group, independent of Retail trait loadouts.
    pub current_group: usize,
    /// Direct stored allowance when supplied; otherwise use level records.
    pub allowance: Option<u32>,
    pub level_allowances: HashMap<u32, LevelAllowance>,
    /// EMULATED lookup inputs: native effective/base-level lifecycle is unknown.
    pub effective_level: u32,
    pub base_level: u32,
    pub aura_grants: HashSet<u32>,
    /// Enabled type-224 grants for explicit non-player aura subjects, by GUID.
    pub subject_aura_grants: HashMap<String, HashSet<u32>>,
    pub inspection: Option<Inspection>,
}
