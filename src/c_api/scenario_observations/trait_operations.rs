//! Supplied trait configuration metadata and mass-operation paths.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, project, read_input,
    register_methods, set_table_array,
};
use crate::lua_api::{SimState, methods::table_set};
use crate::lua_bridge::FromStack;
#[cfg(feature = "retail-12-1-5")]
use crate::traits::TRAIT_TREE_DB;
use crate::traits::{TRAIT_ENTRY_DB, TRAIT_NODE_DB};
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
            ("RefundAllRanks", refund_all),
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

fn finish(state: &mut LuaState, ranks: Option<Vec<Rank>>) -> LuaResult<u32> {
    let success = ranks.is_some();
    if let Some(ranks) = ranks {
        for rank in ranks {
            crate::lua_api::globals::missing_surface::traits::fire_trait_node_changed_with_dependents(state, rank.node);
            crate::lua_api::globals::missing_surface::traits::fire_trait_tree_currency_info_updated_for_node(state, rank.node);
        }
    }
    state.push(Val::Bool(success));
    Ok(1)
}

fn read_target(state: &LuaState) -> LuaResult<(i32, u32)> {
    Ok((i32::from_stack(state, 1)?, u32::from_stack(state, 2)?))
}

fn refund_all(state: &mut LuaState) -> LuaResult<u32> {
    let (config, node) = read_target(state)?;
    let ranks = refund_nodes(&mut *borrow_state_mut(state)?, config, node, &[node]);
    finish(state, ranks)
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
    let (config, node) = read_target(state)?;
    let entry = u32::from_stack(state, 3)?;
    let ranks = {
        let mut sim = borrow_state_mut(state)?;
        let path = editable_config(&sim, config)
            .and_then(|data| data.refund_paths.get(&node))
            .cloned();
        let selected = snapshot(&sim, node).selection;
        let valid = TRAIT_NODE_DB
            .get(&node)
            .is_some_and(|data| data.entry_ids.contains(&entry));
        if valid && selected.is_none_or(|current| current == entry) {
            path.and_then(|path| refund_nodes(&mut sim, config, node, &path))
        } else {
            None
        }
    };
    finish(state, ranks)
}

fn repurchase(state: &mut LuaState) -> LuaResult<u32> {
    let (config, node) = read_target(state)?;
    let entry = Option::<u32>::from_stack(state, 3)?;
    let ranks = restore_refund(&mut *borrow_state_mut(state)?, config, node, entry);
    finish(state, ranks)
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
            || (r.node == node && entry.is_some_and(|entry| Some(entry) != r.selection))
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
    let (config, node) = read_target(state)?;
    let ranks = purchase_nodes(&mut *borrow_state_mut(state)?, config, node);
    finish(state, ranks)
}

fn purchase_nodes(sim: &mut SimState, config: i32, target: u32) -> Option<Vec<Rank>> {
    let metadata = editable_config(sim, config)?;
    let path = metadata.purchase_paths.get(&target)?;
    if !path.contains(&target) || !path.iter().all(|&node| valid_node(metadata, node)) {
        return None;
    }
    let ranks = path
        .iter()
        .map(|&node| purchase_rank(sim, node))
        .collect::<Option<Vec<_>>>()?;
    apply(sim, &ranks);
    Some(ranks)
}

fn purchase_rank(sim: &SimState, node: u32) -> Option<Rank> {
    let mut rank = snapshot(sim, node);
    let data = TRAIT_NODE_DB.get(&node)?;
    let entry = rank
        .selection
        .or_else(|| (data.entry_ids.len() == 1).then(|| data.entry_ids[0]))?;
    let max = TRAIT_ENTRY_DB.get(&entry)?.max_ranks;
    if rank.rank >= max {
        return None;
    }
    rank.rank += 1;
    rank.selection = Some(entry);
    Some(rank)
}

#[cfg(feature = "retail-12-1-5")]
fn reset_tree(state: &mut LuaState) -> LuaResult<u32> {
    let (config, tree) = read_target(state)?;
    let ranks = reset(&mut *borrow_state_mut(state)?, config, tree);
    finish(state, ranks)
}

#[cfg(feature = "retail-12-1-5")]
fn reset(sim: &mut SimState, config: i32, tree: u32) -> Option<Vec<Rank>> {
    let metadata = editable_config(sim, config)?;
    if metadata.tree_id != tree {
        return None;
    }
    let tree = TRAIT_TREE_DB.get(&tree)?;
    let ranks: Vec<_> = tree
        .node_ids
        .iter()
        .map(|&node| Rank {
            node,
            rank: 0,
            selection: None,
        })
        .filter(|rank| snapshot(sim, rank.node).rank > 0)
        .collect();
    apply(sim, &ranks);
    forget_refunds(sim, config);
    Some(ranks)
}
