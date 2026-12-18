//! EMULATED character inputs for WM90's ordinary seven-by-three talent grid.
//! Ordinary-grid rows remain host supplied. Camelot trait trees and currencies
//! additionally use the pinned 70707 DB2 catalog.

use std::collections::{HashMap, HashSet};

#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub mod catalog;
#[rustfmt::skip]
mod currency_sources;
#[cfg(feature = "client-wowforever")]
pub mod specializations;
#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub(crate) mod spell_catalog;
#[cfg(feature = "client-wowforever")]
pub(crate) mod legacy_reset;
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

// INFERRED R88h96/R88h97: non-beta scenario uses source set 61. Set 60
// contains the 16-point beta participation gift. Native district choice is unknown.
const LEGACY_SCENARIO_SOURCE_SET: u32 = 61;

fn selected_sources(
    currency: u32,
) -> impl Iterator<Item = &'static currency_sources::CurrencySource> {
    currency_sources::SOURCES.iter().filter(move |source| {
        source.currency == currency && matches!(source.district_set, 0 | LEGACY_SCENARIO_SOURCE_SET)
    })
}

fn currency_cap(currency: u32) -> Option<u32> {
    match currency {
        LEGACY_CURRENCY => Some(LEGACY_POINT_MAX),
        CLASS_CURRENCY => Some(CLASS_POINT_MAX),
        _ => None,
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn max_available_currency(currency: u32, limit_by_sourced_max: bool) -> u32 {
    let max = selected_sources(currency)
        .map(|source| source.amount)
        .sum::<u32>();
    if limit_by_sourced_max {
        max.min(currency_cap(currency).unwrap_or(0))
    } else {
        max
    }
}

fn acquired_entry(sim: &crate::lua_api::SimState, entry: u32) -> bool {
    entry == 0
        || sim.talents.node_ranks.iter().any(|(&id, &rank)| {
            rank > 0
                && crate::traits::TRAIT_NODE_DB
                    .get(&id)
                    .is_some_and(|node| node.entry_ids.contains(&entry))
        })
}

fn source_earned(
    sim: &crate::lua_api::SimState,
    source: &currency_sources::CurrencySource,
) -> bool {
    let achievement_met =
        source.achievement == 0 || sim.world.earned_achievements.contains(&source.achievement);
    let level_met = source.player_level <= sim.player.level;
    achievement_met && level_met && acquired_entry(sim, source.entry)
}

pub(crate) fn currency_budget(sim: &crate::lua_api::SimState, currency: u32) -> Option<u32> {
    if !cfg!(feature = "client-wowforever") {
        return None;
    }
    let cap = currency_cap(currency)?;
    let earned = selected_sources(currency)
        .filter(|source| source_earned(sim, source))
        .map(|source| source.amount)
        .sum::<u32>();
    Some(earned.min(cap))
}

// Forever 70707 SharedTraitsDocumentation.lua:338–350.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn get_max_available_trait_currency(
    state: &mut rilua::vm::state::LuaState,
) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let currency = u32::from_stack(state, 1)?;
    let limit = bool::from_stack(state, 2)?;
    state.push(rilua::Val::Num(
        max_available_currency(currency, limit) as f64
    ));
    Ok(1)
}

// Forever 70707 SharedTraitsDocumentation.lua:454–466.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn get_trait_currency_for_achievement(
    state: &mut rilua::vm::state::LuaState,
) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let currency = u32::from_stack(state, 1)?;
    let achievement = i32::from_stack(state, 2)?;
    let amount = selected_sources(currency)
        .filter(|source| source.achievement == achievement && achievement != 0)
        .map(|source| source.amount)
        .sum::<u32>();
    state.push(rilua::Val::Num(amount as f64));
    Ok(1)
}

pub(crate) fn challenge_in_source_set(achievement: i32) -> bool {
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
