//! The starter build of a specialization (`TraitTreeLoadout`, clean room answer 690). See
//! `docs/specs/talents-panel.md`.

use super::hero_talents::points_at_level;
use crate::lua_api::talent_state::{TalentLoadoutState, default_loadout_state_for_spec};
use crate::traits::{TRAIT_NODE_DB, TraitNodeInfo};
use sim_data::class_talent_trees::{STARTER_BUILDS, StarterBuild};
use std::collections::HashMap;

/// `Enum.TraitNodeType.Selection`.
const SELECTION: u32 = 2;

fn steps_of(spec: u32) -> Option<StarterBuild> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return None;
    }
    let index = STARTER_BUILDS
        .binary_search_by_key(&spec, |build| build.0)
        .ok()?;
    Some(STARTER_BUILDS[index].1)
}

pub fn has_starter_build(spec: u32) -> bool {
    steps_of(spec).is_some()
}

/// The purchases (node, entry or 0) that the ranks do not have yet, in order.
pub fn missing_steps(
    spec: u32,
    ranks: &HashMap<u32, u32>,
) -> impl Iterator<Item = (u32, u32)> + '_ {
    let mut wanted = HashMap::new();
    let steps = steps_of(spec).unwrap_or_default().iter().copied();
    steps.filter(move |(node, _)| {
        let rank = wanted.entry(*node).or_insert(0);
        *rank += 1;
        ranks.get(node).copied().unwrap_or(0) < *rank
    })
}

/// The ranks of the build as far as the points of the level go.
pub(crate) fn loadout_at_level(
    spec: u32,
    level: i32,
    currencies: &HashMap<u32, u32>,
) -> TalentLoadoutState {
    let mut loadout = default_loadout_state_for_spec(spec);
    let mut spent: HashMap<u32, u32> = HashMap::new();
    for &(node, entry) in steps_of(spec).unwrap_or_default() {
        let currency = currencies.get(&node).copied().unwrap_or(0);
        let spent = spent.entry(currency).or_insert(0);
        if *spent >= points_at_level(currency, level).unwrap_or(0) {
            continue;
        }
        *spent += 1;
        *loadout.node_ranks.entry(node).or_insert(0) += 1;
        if let Some(entry) = TRAIT_NODE_DB
            .get(&node)
            .and_then(|node| choice(node, entry))
        {
            loadout.node_selections.insert(node, entry);
        }
    }
    loadout
}

/// INFERRED: a step on a choice node without an entry takes the first one.
fn choice(node: &TraitNodeInfo, entry: u32) -> Option<u32> {
    let entry = Some(entry).filter(|&entry| entry != 0);
    (node.node_type == SELECTION).then(|| entry.or_else(|| node.entry_ids.first().copied()))?
}
