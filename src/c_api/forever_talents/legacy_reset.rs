//! INFERRED: Camelot legacy resets stage refunds against the selected tree's
//! purchased state. The shared currency is refunded before notifying the UI.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::talent_state::{TalentLoadoutState, TalentState};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use crate::traits::TRAIT_TREE_DB;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Forever 70707 SharedTraitsDocumentation.lua:687–700.
    table_set_rust_fn_static(state, ns, "ResetTree", reset)
}

fn reset(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let tree = u32::from_stack(state, 2)?;
    let success = config == tree as i32 && super::legacy_tree(tree);
    if success {
        let nodes = stage_reset(&mut borrow_state_mut(state)?.talents, tree);
        notify_tree(state, tree, &nodes)?;
    }
    state.push(Val::Bool(success));
    Ok(1)
}

fn snapshot_tree(talents: &TalentState, tree: u32) -> TalentLoadoutState {
    let ids = &TRAIT_TREE_DB[&tree].node_ids;
    TalentLoadoutState {
        node_ranks: ids
            .iter()
            .filter_map(|id| talents.node_ranks.get(id).map(|&rank| (*id, rank)))
            .collect(),
        node_selections: ids
            .iter()
            .filter_map(|id| talents.node_selections.get(id).map(|&entry| (*id, entry)))
            .collect(),
    }
}

fn stage_reset(talents: &mut TalentState, tree: u32) -> Vec<u32> {
    let config = tree as i32;
    let before = snapshot_tree(talents, tree);
    if !talents.has_staged_changes(config) {
        talents.committed_config_states.insert(config, before);
    }
    let empty = TalentLoadoutState::default();
    let nodes = apply_tree(talents, tree, &empty);
    talents.config_states.insert(config, empty);
    nodes
}

fn apply_tree(talents: &mut TalentState, tree: u32, target: &TalentLoadoutState) -> Vec<u32> {
    let nodes = TRAIT_TREE_DB[&tree].node_ids;
    for &id in nodes {
        talents.set_node_selection(id, target.node_selections.get(&id).copied());
        talents.set_node_rank(id, target.node_ranks.get(&id).copied().unwrap_or(0));
    }
    nodes.to_vec()
}

pub(crate) fn sync_working(talents: &mut TalentState, config: i32) {
    if super::legacy_tree(config as u32) && talents.config_states.contains_key(&config) {
        let working = snapshot_tree(talents, config as u32);
        talents.config_states.insert(config, working);
    }
}

pub(crate) fn finish(state: &mut LuaState, config: i32, rollback: bool) -> LuaResult<u32> {
    let nodes = finish_tree(&mut borrow_state_mut(state)?.talents, config, rollback);
    if let Some(nodes) = &nodes {
        notify_tree(state, config as u32, nodes)?;
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(config.into())])?;
    }
    state.push(Val::Bool(nodes.is_some()));
    Ok(1)
}

fn finish_tree(talents: &mut TalentState, config: i32, rollback: bool) -> Option<Vec<u32>> {
    let baseline = talents.committed_config_states.remove(&config)?;
    talents.config_states.remove(&config);
    let nodes = if rollback {
        apply_tree(talents, config as u32, &baseline)
    } else {
        Vec::new()
    };
    Some(nodes)
}

fn notify_tree(state: &mut LuaState, tree: u32, nodes: &[u32]) -> LuaResult<()> {
    for &node in nodes {
        dispatch_event_now(state, "TRAIT_NODE_CHANGED", &[Val::Num(node.into())])?;
    }
    dispatch_event_now(
        state,
        "TRAIT_TREE_CURRENCY_INFO_UPDATED",
        &[Val::Num(tree.into())],
    )
}
