//! Supplied trait configuration metadata and mass-operation paths.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, project, read_input,
    register_methods, set_table_array,
};
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::class_talent_load::send_whole_tree;
use crate::lua_api::globals::missing_surface::traits::{
    c_traits::change_trait_nodes, purchase::purchase_all, refund::RankChange,
    refund_all::c_traits_refund_all_ranks,
};
use crate::lua_api::{SimState, methods::table_set};
use crate::lua_bridge::FromStack;
use crate::traits::TRAIT_NODE_DB;
#[cfg(feature = "retail-12-1-5")]
use crate::traits::TRAIT_TREE_DB;
use rilua::{LuaResult, Val, vm::state::LuaState};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TraitOperations {
    configs: BTreeMap<i32, Config>,
    ready_for_commit: bool,
    inspect_strings: BTreeMap<String, String>,
    increases: Vec<Increase>,
    #[serde(skip)]
    refunded: BTreeMap<(i32, u32), Vec<Rank>>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Config {
    tree_id: u32,
    edit_error: String,
    widget_set_id: Option<u32>,
    #[serde(default)]
    purchase_paths: BTreeMap<u32, Vec<u32>>,
    #[serde(default)]
    refund_paths: BTreeMap<u32, Vec<u32>>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Increase {
    node_id: u32,
    entry_id: u32,
    item_name_increasing: String,
    item_quality_increasing: u32,
    num_points_increased: u32,
}

#[derive(Clone, Copy, Debug)]
struct Rank {
    node: u32,
    rank: u32,
    selection: Option<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .trait_operations = input;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    register_methods(
        state,
        "C_Traits",
        &[
            ("CanEditConfig", can_edit_config),
            ("IsReadyForCommit", ready_for_commit),
            ("GetTraitSystemWidgetSetID", widget_set),
            ("GetIncreasedTraitData", increased_traits),
            ("GenerateInspectImportString", inspect_string),
            ("RefundAllRanks", c_traits_refund_all_ranks),
            ("CascadeRepurchaseRanks", repurchase),
            ("ClearCascadeRepurchaseHistory", clear_repurchase_history),
            ("TryPurchaseToNode", purchase_path),
            ("TryRefundToNode", refund_path),
        ],
    )?;
    #[cfg(feature = "retail-12-1-5")]
    register_methods(state, "C_Traits", &[("ResetTree", reset_tree)])?;
    Ok(())
}

fn can_edit_config(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let error = borrow_state(state)?
        .scenario_observations
        .trait_operations
        .configs
        .get(&config)
        .map(|config| config.edit_error.clone());
    let can_edit = error.as_ref().is_some_and(String::is_empty);
    let message = create_string(state, error.as_deref().unwrap_or(""));
    state.push(Val::Bool(can_edit));
    state.push(message);
    Ok(2)
}

fn ready_for_commit(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.trait_operations.ready_for_commit))
}

fn widget_set(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let id = borrow_state(state)?
        .scenario_observations
        .trait_operations
        .configs
        .get(&config)
        .and_then(|config| config.widget_set_id);
    let Some(id) = id else { return Ok(0) };
    state.push(Val::Num(id.into()));
    Ok(1)
}

fn inspect_string(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let text = borrow_state(state)?
        .scenario_observations
        .trait_operations
        .inspect_strings
        .get(&unit)
        .cloned();
    let result = create_string(state, text.as_deref().unwrap_or(""));
    state.push(result);
    Ok(1)
}

fn increased_traits(state: &mut LuaState) -> LuaResult<u32> {
    let node = u32::from_stack(state, 1)?;
    let entry = u32::from_stack(state, 2)?;
    let rows: Vec<_> = borrow_state(state)?
        .scenario_observations
        .trait_operations
        .increases
        .iter()
        .filter(|row| row.node_id == node && row.entry_id == entry)
        .cloned()
        .collect();
    let table = create_table(state);
    state.push(table);
    for (index, row) in rows.into_iter().enumerate() {
        let info = encode_increase(state, &row);
        set_table_array(state, table, index as i64 + 1, info);
    }
    Ok(1)
}

fn encode_increase(state: &mut LuaState, row: &Increase) -> Val {
    let info = create_table(state);
    let name = create_string(state, &row.item_name_increasing);
    table_set(state, info, "itemNameIncreasing", name);
    table_set(
        state,
        info,
        "itemQualityIncreasing",
        Val::Num(row.item_quality_increasing.into()),
    );
    table_set(
        state,
        info,
        "numPointsIncreased",
        Val::Num(row.num_points_increased.into()),
    );
    info
}

fn editable_config(sim: &SimState, id: i32) -> Option<&Config> {
    let config = sim
        .scenario_observations
        .trait_operations
        .configs
        .get(&id)?;
    (sim.talents.is_active_config(id)
        && sim.talents.can_change_talents
        && config.edit_error.is_empty())
    .then_some(config)
}

fn valid_node(config: &Config, node: u32) -> bool {
    TRAIT_NODE_DB
        .get(&node)
        .is_some_and(|record| record.tree_id == config.tree_id)
}

fn snapshot(sim: &SimState, node: u32) -> Rank {
    Rank {
        node,
        rank: sim.talents.node_ranks.get(&node).copied().unwrap_or(0),
        selection: sim.talents.node_selections.get(&node).copied(),
    }
}

fn apply(sim: &mut SimState, ranks: &[Rank]) {
    for rank in ranks {
        sim.talents.set_node_selection(rank.node, rank.selection);
        sim.talents.set_node_rank(rank.node, rank.rank);
    }
}

fn rank_change(ranks: Option<Vec<Rank>>) -> RankChange {
    let success = ranks.is_some();
    let nodes = ranks.into_iter().flatten().map(|rank| rank.node).collect();
    RankChange { success, nodes }
}

fn refund_nodes(sim: &mut SimState, config: i32, target: u32, nodes: &[u32]) -> Option<Vec<Rank>> {
    let metadata = editable_config(sim, config)?;
    if !nodes.contains(&target) || !nodes.iter().all(|&node| valid_node(metadata, node)) {
        return None;
    }
    let previous: Vec<_> = nodes
        .iter()
        .map(|&node| snapshot(sim, node))
        .filter(|rank| rank.rank > 0)
        .collect();
    if previous.is_empty() {
        return None;
    }
    let cleared: Vec<_> = previous
        .iter()
        .map(|rank| Rank {
            node: rank.node,
            rank: 0,
            selection: None,
        })
        .collect();
    apply(sim, &cleared);
    sim.scenario_observations
        .trait_operations
        .refunded
        .insert((config, target), previous);
    Some(cleared)
}

fn refund_path(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let entry = u32::from_stack(state, 3)?;
    change_trait_nodes(state, |sim, node| {
        let path = editable_config(sim, config)
            .and_then(|data| data.refund_paths.get(&node))
            .cloned();
        let selected = snapshot(sim, node).selection;
        let valid = TRAIT_NODE_DB
            .get(&node)
            .is_some_and(|data| data.entry_ids.contains(&entry));
        let path = path.filter(|_| valid && selected.is_none_or(|current| current == entry));
        rank_change(path.and_then(|path| refund_nodes(sim, config, node, &path)))
    })
}

fn repurchase(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let entry = Option::<u32>::from_stack(state, 3)?;
    change_trait_nodes(state, |sim, node| {
        rank_change(restore_refund(sim, config, node, entry))
    })
}

fn clear_repurchase_history(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    forget_refunds(&mut *borrow_state_mut(state)?, config);
    Ok(0)
}

fn forget_refunds(sim: &mut SimState, config: i32) {
    sim.scenario_observations
        .trait_operations
        .refunded
        .retain(|(id, _), _| *id != config);
}

fn restore_refund(
    sim: &mut SimState,
    config: i32,
    node: u32,
    entry: Option<u32>,
) -> Option<Vec<Rank>> {
    editable_config(sim, config)?;
    let records = sim
        .scenario_observations
        .trait_operations
        .refunded
        .get(&(config, node))?;
    if records.iter().any(|r| {
        snapshot(sim, r.node).rank != 0
            || (r.node == node && entry.zip(r.selection).is_some_and(|(new, old)| new != old))
    }) {
        return None;
    }
    let ranks = sim
        .scenario_observations
        .trait_operations
        .refunded
        .remove(&(config, node))?;
    apply(sim, &ranks);
    Some(ranks)
}

fn purchase_path(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    change_trait_nodes(state, |sim, node| {
        rank_change(purchase_nodes(sim, config, node))
    })
}

fn purchase_nodes(sim: &mut SimState, config: i32, target: u32) -> Option<Vec<Rank>> {
    let metadata = editable_config(sim, config)?;
    let path = metadata.purchase_paths.get(&target)?;
    if !path.contains(&target) || !path.iter().all(|&node| valid_node(metadata, node)) {
        return None;
    }
    let path = path.clone();
    for &node in &path {
        purchase_all(sim, node, false);
    }
    let ranks: Vec<_> = path.iter().map(|&node| snapshot(sim, node)).collect();
    ranks
        .first()
        .is_some_and(|first| first.rank > 0)
        .then_some(ranks)
}

#[cfg(feature = "retail-12-1-5")]
fn reset_tree(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let tree = u32::from_stack(state, 2)?;
    let success = reset(&mut *borrow_state_mut(state)?, config, tree);
    if success {
        send_whole_tree(state, Some(tree))?;
    }
    state.push(Val::Bool(success));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn reset(sim: &mut SimState, config: i32, tree: u32) -> bool {
    if editable_config(sim, config).is_none_or(|metadata| metadata.tree_id != tree) {
        return false;
    }
    let Some(tree) = TRAIT_TREE_DB.get(&tree) else {
        return false;
    };
    for &node in tree.node_ids {
        if snapshot(sim, node).rank > 0 {
            sim.talents.set_node_selection(node, None);
            sim.talents.set_node_rank(node, 0);
        }
    }
    forget_refunds(sim, config);
    true
}
