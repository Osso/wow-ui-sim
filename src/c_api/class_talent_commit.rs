//! Staged class talent config, committed by the original Apply button.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::talent_state::{TalentLoadoutState, TalentState};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Retail and Forever ClassTalentsDocumentation.lua:43–55.
    table_set_rust_fn_static(state, ns, "CommitConfig", commit_config)?;
    table_set_rust_fn_static(state, ns, "SaveConfig", save_config)
}

/// VERIFIED (clean-room 508-B): false for a missing config. INFERRED: it stores the committed talents
/// in the saved loadout. UNKNOWN: the event of a save, so none is sent.
fn save_config(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let saved = {
        let talents = &mut borrow_state_mut(state)?.talents;
        let committed = talents
            .committed_loadout_state(talents.active_config_id)
            .cloned();
        committed.is_some_and(|loadout| store_loadout(talents, config, loadout))
    };
    state.push(Val::Bool(saved));
    Ok(1)
}

/// The active config already holds its own talents, with its staged changes.
fn store_loadout(talents: &mut TalentState, config: i32, loadout: TalentLoadoutState) -> bool {
    if !talents.config_states.contains_key(&config) {
        return false;
    }
    if config != talents.active_config_id {
        talents.config_states.insert(config, loadout.clone());
        talents.committed_config_states.insert(config, loadout);
    }
    true
}

fn commit_config(state: &mut LuaState) -> LuaResult<u32> {
    let saved = Option::<i32>::from_stack(state, 1)?;
    finish_commit(state, saved)
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn commit_active_trait_config(state: &mut LuaState) -> LuaResult<u32> {
    finish_commit(state, None)
}

fn finish_commit(state: &mut LuaState, saved: Option<i32>) -> LuaResult<u32> {
    let committed = {
        let mut sim = borrow_state_mut(state)?;
        // A committed rank can give a spell.
        sim.usability_watch.mark_dirty();
        commit_working_config(&mut sim.talents, saved)
    };
    if let Some(config) = committed {
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(config.into())])?;
    }
    state.push(Val::Bool(committed.is_some()));
    Ok(1)
}

fn commit_working_config(talents: &mut TalentState, saved: Option<i32>) -> Option<i32> {
    let active = talents.active_config_id;
    if !talents.can_change_talents || !talents.has_staged_changes(active) {
        return None;
    }
    let working = talents.working_loadout_state(active)?.clone();
    if saved.is_some_and(|config| !store_loadout(talents, config, working.clone())) {
        return None;
    }
    talents.committed_config_states.insert(active, working);
    Some(active)
}
