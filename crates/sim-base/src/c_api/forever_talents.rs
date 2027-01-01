//! EMULATED character inputs for WM90's ordinary seven-by-three talent grid.
//! Ordinary-grid rows remain host supplied. Camelot trait trees and currencies
//! additionally use the pinned 70707 DB2 catalog.

use std::collections::{HashMap, HashSet};

#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub mod catalog;
#[rustfmt::skip]
pub mod currency_sources;
#[cfg(feature = "client-wowforever")]
pub mod specializations;

// Pinned LegacyConstantsDocumentation.lua and TraitTreeXTraitCurrency.csv.
pub const LEGACY_CURRENCY: u32 = 4225;
pub const LEGACY_TREES: [u32; 3] = [1187, 1188, 1189];

pub fn legacy_tree(tree_id: u32) -> bool {
    cfg!(feature = "client-wowforever") && LEGACY_TREES.contains(&tree_id)
}

// INFERRED R88h96/R88h97: non-beta scenario uses source set 61. Set 60
// contains the 16-point beta participation gift. Native district choice is unknown.
const LEGACY_SCENARIO_SOURCE_SET: u32 = 61;

pub fn selected_sources(
    currency: u32,
) -> impl Iterator<Item = &'static currency_sources::CurrencySource> {
    currency_sources::SOURCES.iter().filter(move |source| {
        source.currency == currency && matches!(source.district_set, 0 | LEGACY_SCENARIO_SOURCE_SET)
    })
}

pub fn challenge_in_source_set(achievement: i32) -> bool {
    if !cfg!(feature = "client-wowforever") {
        return true;
    }
    let has_source = currency_sources::SOURCES
        .iter()
        .any(|source| source.achievement == achievement);
    !has_source || selected_sources(LEGACY_CURRENCY).any(|source| source.achievement == achievement)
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
