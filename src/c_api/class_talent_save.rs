//! `C_ClassTalents.SaveConfig`: stores the ranks of the active config in a saved loadout (clean-room
//! answer 497). The active config and its staged ranks stay.

use crate::c_api::class_talent_load::{is_own_loadout, send_for_tree};
use crate::lua_api::globals::hero_talents::class_tree_for_spec;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::talent_state::{TalentLoadoutState, TalentState};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// The ranks of a save request; the simulated server stores them at the next tick.
pub(crate) struct PendingSave {
    loadout_id: i32,
    ranks: TalentLoadoutState,
}

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Retail and Forever ClassTalentsDocumentation.lua, SaveConfig.
    table_set_rust_fn_static(state, ns, "SaveConfig", save_config)
}

fn save_config(state: &mut LuaState) -> LuaResult<u32> {
    let loadout_id = i32::from_stack(state, 1)?;
    let requested = request_save(&mut borrow_state_mut(state)?.talents, loadout_id);
    state.push(Val::Bool(requested));
    Ok(1)
}

/// Simulator policy: only a loadout of the present specialization can be stored. The client also
/// sends a request for other combat configs, and the answer of the server is unknown.
/// INFERRED: a second request before the first answer meets the request rate limit.
fn request_save(talents: &mut TalentState, loadout_id: i32) -> bool {
    if talents.pending_save.is_some() || !is_own_loadout(talents, loadout_id) {
        return false;
    }
    let ranks = talents.active_loadout_state();
    if talents.nodes_to_save(&ranks, loadout_id).is_empty() {
        return false;
    }
    talents.pending_save = Some(PendingSave { loadout_id, ranks });
    true
}

/// The events of the client for an update of an existing config (VERIFIED, 497).
pub(crate) fn publish_saved_loadout(state: &mut LuaState) -> LuaResult<()> {
    let Some((loadout_id, nodes)) = store_pending(&mut borrow_state_mut(state)?.talents) else {
        return Ok(());
    };
    for node in nodes {
        dispatch_event_now(state, "TRAIT_NODE_CHANGED", &[Val::Num(node.into())])?;
    }
    let tree = class_tree_for_spec(borrow_state(state)?.talents.active_spec_id);
    send_for_tree(state, "TRAIT_TREE_CURRENCY_INFO_UPDATED", tree)?;
    dispatch_event_now(
        state,
        "TRAIT_CONFIG_UPDATED",
        &[Val::Num(loadout_id.into())],
    )?;
    if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    }
    Ok(())
}

/// Nothing is stored when the loadout was deleted after the request.
fn store_pending(talents: &mut TalentState) -> Option<(i32, Vec<u32>)> {
    let PendingSave { loadout_id, ranks } = talents.pending_save.take()?;
    talents.committed_loadout_state(loadout_id)?;
    let nodes = talents.nodes_to_save(&ranks, loadout_id);
    talents.config_states.insert(loadout_id, ranks.clone());
    talents.committed_config_states.insert(loadout_id, ranks);
    Some((loadout_id, nodes))
}
