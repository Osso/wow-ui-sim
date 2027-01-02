//! `C_ClassTalents.LoadConfig`: copies a saved loadout into the active config (clean-room answers
//! 473 and 494). The active config stays the same, and no `ACTIVE_COMBAT_CONFIG_CHANGED` is sent.

use crate::lua_api::globals::hero_talents::class_tree_for_spec;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_api::state::SimState;
use crate::lua_api::talent_state::TalentState;
use crate::lua_bridge::FromStack;
use crate::traits::{TRAIT_NODE_DB, TRAIT_TREE_DB};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::starter_build::has_starter_build;
use sim_base::lua_api::talent_state::TalentReply;
use std::collections::BTreeSet;

/// `Enum.LoadConfigResult`.
#[derive(Clone, Copy)]
pub(crate) enum LoadResult {
    Error = 0,
    NoChangesNecessary = 1,
    LoadInProgress = 2,
    Ready = 3,
}

pub(crate) fn load_config(state: &mut LuaState) -> LuaResult<u32> {
    let loadout_id = i32::from_stack(state, 1)?;
    let auto_apply = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let (result, learned_nodes) = load_loadout(state, loadout_id, auto_apply)?;
    state.push(Val::Num(f64::from(result as u8)));
    state.push(Val::Nil);
    let nodes = create_table(state);
    for (index, node) in (1..).zip(learned_nodes) {
        crate::c_api::helpers::set_table_array(state, nodes, index, Val::Num(node.into()));
    }
    state.push(nodes);
    Ok(3)
}

fn load_loadout(
    state: &mut LuaState,
    loadout_id: i32,
    auto_apply: bool,
) -> LuaResult<(LoadResult, Vec<u32>)> {
    if !can_load(&borrow_state(state)?.talents, loadout_id) {
        return Ok((LoadResult::Error, Vec::new()));
    }
    roll_back(state)?;
    let tree = class_tree_for_spec(borrow_state(state)?.talents.active_spec_id);
    let learned_nodes = borrow_state_mut(state)?.talents.stage_loadout(loadout_id);
    send_for_tree(state, "TRAIT_TREE_CHANGED", tree)?;
    let Some(learned_nodes) = learned_nodes else {
        return Ok((LoadResult::NoChangesNecessary, Vec::new()));
    };
    if !auto_apply {
        return Ok((LoadResult::Ready, learned_nodes));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.talents.commit_active_config();
    sim.talents.pending_load_reply = Some(TalentReply::Updated(sim.talents.active_config_id));
    // The loaded ranks can give or take spells.
    sim.usability_watch.mark_dirty();
    Ok((LoadResult::LoadInProgress, learned_nodes))
}

/// `C_ClassTalents.SetStarterBuildActive` (VERIFIED, 690-3: the results and the one flag). The
/// server fills in the build (INFERRED); it refuses when the talents cannot change now.
pub(crate) fn set_starter_build_active(state: &mut LuaState) -> LuaResult<u32> {
    let is_active = bool::from_stack(state, 1)?;
    let result = request_starter_build(state, is_active)?;
    state.push(Val::Num(f64::from(result as u8)));
    Ok(1)
}

fn request_starter_build(state: &mut LuaState, is_active: bool) -> LuaResult<LoadResult> {
    let (is_same, has_config) = {
        let talents = &borrow_state(state)?.talents;
        let has_config = talents
            .config_states
            .contains_key(&talents.active_config_id);
        (talents.is_starter_build_active() == is_active, has_config)
    };
    if !has_config {
        return Ok(LoadResult::Error);
    }
    if is_same && !is_active {
        return Ok(LoadResult::NoChangesNecessary);
    }
    roll_back(state)?;
    if is_same {
        return Ok(LoadResult::NoChangesNecessary);
    }
    answer_starter_build(&mut *borrow_state_mut(state)?, is_active);
    Ok(LoadResult::LoadInProgress)
}

fn answer_starter_build(sim: &mut SimState, is_active: bool) {
    let level = sim.player.level;
    let talents = &mut sim.talents;
    let is_refused =
        is_active && !(talents.can_change_talents && has_starter_build(talents.active_spec_id));
    if is_refused {
        talents.pending_load_reply = Some(TalentReply::StarterBuildRefused);
        return;
    }
    talents.set_starter_build_active(is_active);
    if is_active {
        talents.commit_starter_build(level);
    }
    talents.pending_load_reply = Some(TalentReply::Updated(talents.active_config_id));
    sim.usability_watch.mark_dirty();
}

/// INFERRED: a load during the commit of another load is refused like one during combat.
fn can_load(talents: &TalentState, loadout_id: i32) -> bool {
    is_own_loadout(talents, loadout_id)
        && talents.can_change_talents
        && talents.pending_load_reply.is_none()
}

/// A saved loadout of the present specialization. The active config is none.
pub(crate) fn is_own_loadout(talents: &TalentState, loadout_id: i32) -> bool {
    let spec_id = talents.active_spec_id;
    let mut loadouts = talents.saved_loadouts.ids_for_spec(spec_id);
    loadouts.any(|id| id == loadout_id)
}

/// The stock window marks its commit as started after `LoadConfig` returns and waits for this
/// event. The client gets it later from the server.
pub fn publish_applied_load(state: &mut LuaState) -> LuaResult<()> {
    let reply = borrow_state_mut(state)?.talents.pending_load_reply.take();
    match reply {
        Some(TalentReply::Updated(id)) => {
            dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(id.into())])
        }
        Some(TalentReply::StarterBuildRefused) => {
            dispatch_event_now(state, "STARTER_BUILD_ACTIVATION_FAILED", &[])
        }
        None => Ok(()),
    }
}

/// The rollback step of `LoadConfig` and of `C_Traits.RollbackConfig` for the active config
/// (VERIFIED, 473). False without staged changes (VERIFIED, 497).
pub fn roll_back(state: &mut LuaState) -> LuaResult<bool> {
    let dropped = borrow_state_mut(state)?.talents.drop_staged_changes();
    if dropped {
        let tree = class_tree_for_spec(borrow_state(state)?.talents.active_spec_id);
        send_whole_tree(state, tree)?;
    }
    Ok(dropped)
}

/// The events of a rollback or a reset of a tree (VERIFIED, 506).
pub fn send_whole_tree(state: &mut LuaState, tree_id: Option<u32>) -> LuaResult<()> {
    let tree = tree_id.and_then(|id| TRAIT_TREE_DB.get(&id));
    let nodes = tree.map_or(&[][..], |tree| tree.node_ids);
    for &node in nodes {
        dispatch_event_now(state, "TRAIT_NODE_CHANGED", &[Val::Num(node.into())])?;
    }
    let sub_trees: BTreeSet<u32> = nodes
        .iter()
        .filter_map(|id| TRAIT_NODE_DB.get(id))
        .map(|node| node.sub_tree_id)
        .filter(|&id| id != 0)
        .collect();
    for sub_tree in sub_trees {
        dispatch_event_now(
            state,
            "TRAIT_SUB_TREE_CHANGED",
            &[Val::Num(sub_tree.into())],
        )?;
    }
    send_for_tree(state, "TRAIT_TREE_CURRENCY_INFO_UPDATED", tree_id)
}

pub(crate) fn send_for_tree(
    state: &mut LuaState,
    event: &str,
    tree_id: Option<u32>,
) -> LuaResult<()> {
    match tree_id {
        Some(id) => dispatch_event_now(state, event, &[Val::Num(id.into())]),
        None => Ok(()),
    }
}
