//! The events of an edit of the active talent config, sent inside the API call (clean room
//! answer 506).
use super::conditions::has_scope;
use super::ranks::ConfigRanks;
use super::{OUT_EDGES, TRAIT_COND_DB, TRAIT_NODE_DB, TRAIT_TREE_DB};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, create_table, table_set};
use crate::traits::{TraitNodeInfo, TraitTreeInfo};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

/// What an edit can change for nodes that it does not touch.
pub(super) struct Dependencies {
    tree: Option<&'static TraitTreeInfo>,
    /// The met conditions of the tree that count spent points.
    met_tiers: BTreeSet<u32>,
    sub_tree: Option<u32>,
}

impl Dependencies {
    /// The state of the tree of a node.
    pub(super) fn of_node(sim: &SimState, node: u32) -> Self {
        let node = TRAIT_NODE_DB.get(&node);
        Self::of_tree(sim, node.and_then(|node| TRAIT_TREE_DB.get(&node.tree_id)))
    }

    fn of_tree(sim: &SimState, tree: Option<&'static TraitTreeInfo>) -> Self {
        let character = ConfigRanks::active(sim).character;
        let conditions: BTreeSet<u32> = nodes_of(tree).flat_map(condition_ids).collect();
        let is_met_tier = |id: &u32| {
            let cond = TRAIT_COND_DB.get(id);
            cond.is_some_and(|cond| has_scope(cond) && character.meets(cond))
        };
        Self {
            tree,
            met_tiers: conditions.into_iter().filter(is_met_tier).collect(),
            sub_tree: ConfigRanks::active(sim).hero_subtree(),
        }
    }
}

/// First each changed node with its edge neighbours and the currency, then the nodes behind the
/// tiers that opened or closed, then the change of the hero tree. Later passes can repeat a node.
pub(super) fn send_edit(
    state: &mut LuaState,
    nodes: &[u32],
    before: &Dependencies,
) -> LuaResult<()> {
    for &node in nodes {
        send_node_with_neighbours(state, node)?;
        if let Some(node) = TRAIT_NODE_DB.get(&node) {
            send(state, "TRAIT_TREE_CURRENCY_INFO_UPDATED", node.tree_id)?;
        }
    }
    let after = Dependencies::of_tree(&*borrow_state(state)?, before.tree);
    for node in nodes_behind_changed_tiers(before, &after) {
        send(state, "TRAIT_NODE_CHANGED", node)?;
    }
    if before.sub_tree != after.sub_tree {
        send_sub_tree(state, before.tree, after.sub_tree, true)?;
        send_sub_tree(state, before.tree, before.sub_tree, false)?;
    }
    Ok(())
}

fn send_node_with_neighbours(state: &mut LuaState, node: u32) -> LuaResult<()> {
    let targets = OUT_EDGES.get(&node).into_iter().flatten();
    let edges = TRAIT_NODE_DB.get(&node).map_or(&[][..], |node| node.edges);
    let sources = edges.iter().map(|edge| edge.source_node_id);
    let mut sent = BTreeSet::new();
    let neighbours = targets.map(|&(child, _)| child).chain(sources);
    for id in std::iter::once(node).chain(neighbours) {
        if sent.insert(id) {
            send(state, "TRAIT_NODE_CHANGED", id)?;
        }
    }
    Ok(())
}

fn nodes_behind_changed_tiers(before: &Dependencies, after: &Dependencies) -> Vec<u32> {
    let changed: BTreeSet<_> = before
        .met_tiers
        .symmetric_difference(&after.met_tiers)
        .collect();
    nodes_of(before.tree)
        .filter(|node| condition_ids(node).any(|id| changed.contains(&id)))
        .map(|node| node.id)
        .collect()
}

/// The partial record of each member holds only `subTreeActive`.
fn send_sub_tree(
    state: &mut LuaState,
    tree: Option<&'static TraitTreeInfo>,
    sub_tree: Option<u32>,
    is_active: bool,
) -> LuaResult<()> {
    let Some(sub_tree) = sub_tree else {
        return Ok(());
    };
    send(state, "TRAIT_SUB_TREE_CHANGED", sub_tree)?;
    for node in nodes_of(tree).filter(|node| node.sub_tree_id == sub_tree) {
        let partial = create_table(state);
        table_set(state, partial, "subTreeActive", Val::Bool(is_active));
        let arguments = [Val::Num(node.id.into()), partial];
        dispatch_event_now(state, "TRAIT_NODE_CHANGED_PARTIAL", &arguments)?;
    }
    Ok(())
}

fn send(state: &mut LuaState, event: &str, id: u32) -> LuaResult<()> {
    dispatch_event_now(state, event, &[Val::Num(id.into())])
}

fn nodes_of(tree: Option<&'static TraitTreeInfo>) -> impl Iterator<Item = &'static TraitNodeInfo> {
    let ids = tree.map_or(&[][..], |tree| tree.node_ids);
    ids.iter().filter_map(|id| TRAIT_NODE_DB.get(id))
}

fn condition_ids(node: &TraitNodeInfo) -> impl Iterator<Item = u32> {
    node.cond_ids.iter().chain(node.group_cond_ids).copied()
}
