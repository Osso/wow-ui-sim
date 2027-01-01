//! Supplied trait configuration metadata and mass-operation paths.
#[cfg(feature = "retail-12-1-5")]
use super::borrow_state_mut;
use super::register_methods;
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::class_talent_load::send_whole_tree;
use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::c_traits::change_trait_nodes;
use crate::lua_api::globals::missing_surface::traits::purchase::purchase_all;
use crate::lua_api::globals::missing_surface::traits::refund_all::c_traits_refund_all_ranks;
use crate::lua_bridge::FromStack;
use crate::traits::TRAIT_NODE_DB;
use rilua::LuaResult;
#[cfg(feature = "retail-12-1-5")]
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::c_api::scenario_observations::trait_operations::Rank;
use sim_quests::c_api::scenario_observations::trait_operations::can_edit_config;
use sim_quests::c_api::scenario_observations::trait_operations::clear_repurchase_history;
use sim_quests::c_api::scenario_observations::trait_operations::editable_config;
use sim_quests::c_api::scenario_observations::trait_operations::increased_traits;
use sim_quests::c_api::scenario_observations::trait_operations::inspect_string;
use sim_quests::c_api::scenario_observations::trait_operations::rank_change;
use sim_quests::c_api::scenario_observations::trait_operations::ready_for_commit;
use sim_quests::c_api::scenario_observations::trait_operations::refund_nodes;
#[cfg(feature = "retail-12-1-5")]
use sim_quests::c_api::scenario_observations::trait_operations::reset;
use sim_quests::c_api::scenario_observations::trait_operations::restore_refund;
use sim_quests::c_api::scenario_observations::trait_operations::snapshot;
pub(super) use sim_quests::c_api::scenario_observations::trait_operations::supply;
use sim_quests::c_api::scenario_observations::trait_operations::valid_node;
use sim_quests::c_api::scenario_observations::trait_operations::widget_set;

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
