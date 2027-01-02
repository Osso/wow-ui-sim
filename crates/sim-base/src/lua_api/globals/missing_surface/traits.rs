use crate::c_api::forever_talents::legacy_tree;
use crate::c_api::inspect_talents;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::hero_talents;
use crate::lua_api::talent_state;
use crate::specializations;
use crate::spell_description_resolver::TalentRank;
use crate::traits::TRAIT_DEFINITION_DB;
use crate::traits::TRAIT_ENTRY_DB;
use crate::traits::TRAIT_NODE_DB;
#[cfg(feature = "retail-12-1-5")]
use crate::traits::TRAIT_TREE_DB;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_data::class_talent_trees::TAUGHT_SPELLS;
use std::collections::HashMap;
#[cfg(modern_retail_api)]
use std::collections::HashSet;
#[cfg(modern_retail_api)]
use std::sync::LazyLock;
pub mod conditions;
pub mod configs;
pub mod ranks;
pub mod refund;

use conditions::Character;
use configs::GENERIC_CONFIG_ID;
use configs::VIEW_CONFIG_ID;
use ranks::ConfigRanks;

pub const DELVES_COMPANION_CONFIG_ID: i32 = 9201;

/// Run an edit on this config. The edit functions change the active config, so the config of the
/// companion is active during its edit. Send no event in `edit`.
pub fn edit_config<R>(
    sim: &mut crate::lua_api::SimState,
    config: i32,
    edit: impl FnOnce(&mut crate::lua_api::SimState) -> R,
) -> R {
    let is_parked = sim.talents.is_parked_config(config);
    if is_parked {
        sim.talents.swap_parked_config();
    }
    let result = edit(sim);
    if is_parked {
        sim.talents.swap_parked_config();
    }
    result
}

pub fn current_spec_id_from_sim(sim: &crate::lua_api::SimState) -> Option<u32> {
    sim.talents.view_spec_id.or_else(|| player_spec_id(sim))
}

/// The active specialization of the player.
pub fn player_spec_id(state: &crate::lua_api::SimState) -> Option<u32> {
    specializations::specs_for_class(state.player.class_index as u32)
        .nth(state.player.active_spec_index.max(1) as usize - 1)
        .map(|spec| spec.id)
}

/// The spells that the committed ranks of the active class talents give or teach.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn committed_talent_spells(sim: &crate::lua_api::SimState) -> impl Iterator<Item = u32> {
    committed_talents(sim).flat_map(|talent| given_spells(talent.definition.spell_id))
}

/// The spell of a talent and the ones that it teaches: Auras of the Resolute teaches the auras. Known gap: such a
/// spell replaces no other one, and Forever has no list.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn given_spells(talent_spell: u32) -> impl Iterator<Item = u32> {
    let taught: &[(u32, u32)] = if ACTIVE.uses_retail_model() {
        TAUGHT_SPELLS
    } else {
        &[]
    };
    let first = taught.partition_point(|row| row.0 < talent_spell);
    let taught = taught[first..]
        .iter()
        .take_while(move |row| row.0 == talent_spell);
    std::iter::once(talent_spell).chain(taught.map(|row| row.1))
}

/// A spell of a committed talent. It is of the class if a class talent of the tree gives it, also when
/// the player has only a talent of the specialization that gives it too (INFERRED, answer 716). Each
/// other one is of the specialization or its hero tree.
#[cfg(feature = "retail-12-1-5")]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct BookTalent {
    pub(crate) spell_id: u32,
    pub(crate) is_of_class: bool,
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn committed_book_talents(
    sim: &crate::lua_api::SimState,
) -> impl Iterator<Item = BookTalent> {
    committed_talents(sim)
        .filter(|talent| talent.definition.spell_id != 0)
        .flat_map(|talent| {
            let tree = TRAIT_NODE_DB
                .get(&talent.node_id)
                .map_or(0, |node| node.tree_id);
            given_spells(talent.definition.spell_id).map(move |spell_id| BookTalent {
                spell_id,
                is_of_class: CLASS_TALENT_SPELLS.contains(&(tree, spell_id)),
            })
        })
}

/// The spells that the class talents of each tree give or teach. The first currency of a class tree is
/// the one of the class talents.
#[cfg(feature = "retail-12-1-5")]
static CLASS_TALENT_SPELLS: LazyLock<HashSet<(u32, u32)>> = LazyLock::new(|| {
    let (_, currency_of_node) = talent_state::build_currency_maps();
    let costs_class_points = |node: &&crate::traits::TraitNodeInfo| {
        let tree = TRAIT_TREE_DB.get(&node.tree_id);
        let class_points = tree.and_then(|tree| tree.currency_ids.first());
        class_points.is_some() && class_points == currency_of_node.get(&node.id)
    };
    let class_nodes = TRAIT_NODE_DB.values().filter(costs_class_points);
    class_nodes
        .flat_map(|node| node.entry_ids.iter().map(|entry| (node.tree_id, entry)))
        .filter_map(|(tree, entry)| {
            let definition = TRAIT_ENTRY_DB.get(entry)?.definition_id;
            Some((tree, TRAIT_DEFINITION_DB.get(&definition)?.spell_id))
        })
        .flat_map(|(tree, talent)| given_spells(talent).map(move |spell| (tree, spell)))
        .collect()
});

/// The rank of the committed talent whose definition has the spell. VERIFIED (answer 440, c and d): the visible spell
/// does not count, and the first of two definitions with one spell wins. CHOSEN: that is the one with the lowest node.
pub(crate) fn learned_talent(sim: &crate::lua_api::SimState, spell_id: u32) -> Option<TalentRank> {
    let talent = committed_talents(sim)
        .filter(|talent| talent.definition.spell_id == spell_id)
        .min_by_key(|talent| talent.node_id)?;
    Some(TalentRank {
        definition: talent.definition.id,
        rank: talent.rank,
    })
}

/// A committed talent whose spell replaces another one.
#[cfg(modern_retail_api)]
pub struct TalentOverride {
    pub node_id: u32,
    pub base: u32,
    pub replacement: u32,
}

#[cfg(modern_retail_api)]
pub fn committed_overrides(sim: &crate::lua_api::SimState) -> impl Iterator<Item = TalentOverride> {
    committed_talents(sim)
        .filter(|talent| replaces_other_spell(talent.definition))
        .map(|talent| TalentOverride {
            node_id: talent.node_id,
            base: talent.definition.overrides_spell_id,
            replacement: talent.definition.spell_id,
        })
}

/// Some talents name their own spell as the base, and two have no spell.
#[cfg(modern_retail_api)]
fn replaces_other_spell(definition: &crate::traits::TraitDefInfo) -> bool {
    let base = definition.overrides_spell_id;
    base != 0 && definition.spell_id != 0 && base != definition.spell_id
}

/// Whether a talent of the client replaces this spell. Most spells end here, without a look at the talents.
#[cfg(modern_retail_api)]
pub(crate) fn can_be_replaced(spell_id: u32) -> bool {
    static BASES: LazyLock<HashSet<u32>> =
        LazyLock::new(|| override_spells(|definition| definition.overrides_spell_id));
    BASES.contains(&spell_id)
}

/// Whether a talent of the client replaces another spell with this one.
#[cfg(modern_retail_api)]
pub(crate) fn can_replace(spell_id: u32) -> bool {
    static REPLACEMENTS: LazyLock<HashSet<u32>> =
        LazyLock::new(|| override_spells(|definition| definition.spell_id));
    REPLACEMENTS.contains(&spell_id)
}

#[cfg(modern_retail_api)]
fn override_spells(spell_of: fn(&crate::traits::TraitDefInfo) -> u32) -> HashSet<u32> {
    let definitions = TRAIT_DEFINITION_DB.values();
    definitions
        .filter(|definition| replaces_other_spell(definition))
        .map(spell_of)
        .collect()
}

struct CommittedTalent {
    node_id: u32,
    definition: &'static crate::traits::TraitDefInfo,
    rank: u32,
}

/// The committed ranks of the active class talents, with the ranks that a condition grants. A staged rank does not
/// count before the commit.
fn committed_talents(sim: &crate::lua_api::SimState) -> impl Iterator<Item = CommittedTalent> {
    let talents = &sim.talents;
    let loadout = talents.committed_loadout_state(talents.active_config_id);
    loadout.into_iter().flat_map(move |loadout| {
        // Of the committed choice: a staged hero tree does not count before the commit.
        let ranks = ConfigRanks {
            selections: &loadout.node_selections,
            character: Character {
                sim,
                spec: player_spec_id(sim),
                level: sim.player.level,
                ranks: &loadout.node_ranks,
            },
        };
        let hero_subtree = ranks.hero_subtree();
        let granted = conditions::nodes_with_grants(ranks.character.spec);
        let purchased = loadout.node_ranks.keys();
        granted
            .iter()
            .chain(purchased.filter(|&id| !granted.contains(id)))
            .filter_map(|id| TRAIT_NODE_DB.get(id))
            .filter(move |&node| belongs_to_active_talents(node, ranks.character, hero_subtree))
            .flat_map(move |node| {
                let selected = loadout.node_selections.get(&node.id);
                node_talents(node, selected, ranks.owned(node))
            })
    })
}

/// The selected entry, else the entries of the node in their order, each up to its highest rank.
fn node_talents(
    node: &crate::traits::TraitNodeInfo,
    selected: Option<&u32>,
    rank: u32,
) -> Vec<CommittedTalent> {
    let entries = selected.map_or(node.entry_ids, std::slice::from_ref);
    let mut left = rank;
    let ranks = entries.iter().filter_map(|id| {
        let entry = TRAIT_ENTRY_DB.get(id)?;
        let rank = left.min(entry.max_ranks);
        left -= rank;
        (rank > 0).then_some((entry.definition_id, rank))
    });
    ranks
        .filter_map(|(definition, rank)| {
            Some(CommittedTalent {
                node_id: node.id,
                definition: TRAIT_DEFINITION_DB.get(&definition)?,
                rank,
            })
        })
        .collect()
}

/// The host can change the class or the specialization without the talent config.
fn belongs_to_active_talents(
    node: &crate::traits::TraitNodeInfo,
    character: Character,
    hero_subtree: Option<u32>,
) -> bool {
    character.spec.and_then(class_talent_tree_for_spec) == Some(node.tree_id)
        && character.sees(node)
        && (node.sub_tree_id == 0 || hero_subtree == Some(node.sub_tree_id))
}

fn spec_set_contains_spec(spec_set_id: u32, spec_id: Option<u32>) -> bool {
    spec_set_id == 0 || spec_id.map(hero_talents::spec_id_to_spec_set) == Some(spec_set_id)
}

/// `Enum.TraitNodeFlag.ActiveAtFirstRank`.
const ACTIVE_AT_FIRST_RANK: u32 = 16;
/// `Enum.TraitEdgeType`; the other types never make an edge active.
pub const SUFFICIENT_FOR_AVAILABILITY: u32 = 2;
pub const REQUIRED_FOR_AVAILABILITY: u32 = 3;
pub const MUTUALLY_EXCLUSIVE: u32 = 4;

pub fn class_talent_tree_for_spec(spec_id: u32) -> Option<u32> {
    hero_talents::class_tree_for_spec(spec_id)
}

pub fn config_loadout(
    sim: &crate::lua_api::SimState,
    config: i32,
) -> Option<&talent_state::TalentLoadoutState> {
    if let Some(loadout) = inspect_talents::loadout_for_config(sim, config) {
        return Some(loadout);
    }
    let talents = &sim.talents;
    if talents.is_parked_config(config) {
        return talents.working_loadout_state(config);
    }
    if cfg!(feature = "client-wowforever") && !talents.is_active_config(config) {
        return talents.working_loadout_state(config);
    }
    None
}

fn spec_id_for_config_query(config_id: i32, sim: &crate::lua_api::SimState) -> Option<u32> {
    if inspect_talents::is_inspect_config(config_id) {
        return inspect_talents::inspected_spec(sim);
    }
    sim.talents
        .spec_of_config(config_id)
        .or_else(|| current_spec_id_from_sim(sim).filter(|_| is_config_without_spec(config_id)))
}

/// The level that the conditions of a config test: that of the inspected unit, of the viewed loadout
/// or of the player.
pub fn level_for_config_query(config_id: i32, sim: &crate::lua_api::SimState) -> i32 {
    let other = if inspect_talents::is_inspect_config(config_id) {
        inspect_talents::inspected_level(sim)
    } else if config_id == VIEW_CONFIG_ID {
        sim.talents.view_level
    } else {
        None
    };
    other.unwrap_or(sim.player.level)
}

/// The configs that belong to the player and to no specialization. An unknown number has no
/// specialization, so that it shows no talents of the present one.
fn is_config_without_spec(config_id: i32) -> bool {
    const STARTER_BUILD_CONFIG_ID: i32 = -2;
    let known = [
        GENERIC_CONFIG_ID,
        DELVES_COMPANION_CONFIG_ID,
        STARTER_BUILD_CONFIG_ID,
        VIEW_CONFIG_ID,
    ];
    known.contains(&config_id) || legacy_tree(config_id as u32)
}

fn rank_at(ranks: &HashMap<u32, u32>, id: Option<u32>) -> u32 {
    id.and_then(|id| ranks.get(&id).copied())
        .unwrap_or_default()
}
