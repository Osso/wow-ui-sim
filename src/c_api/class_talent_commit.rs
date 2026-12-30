//! Staged class talent config, committed by the original Apply button.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::talent_state::TalentState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Retail and Forever ClassTalentsDocumentation.lua:43–55.
    table_set_rust_fn_static(state, ns, "CommitConfig", commit_config)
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
    let saved = saved.filter(|&config| config != active);
    if saved.is_some_and(|config| !talents.config_states.contains_key(&config)) {
        return None;
    }
    let working = talents.working_loadout_state(active)?.clone();
    if let Some(saved) = saved {
        talents.config_states.insert(saved, working.clone());
        talents
            .committed_config_states
            .insert(saved, working.clone());
    }
    talents.committed_config_states.insert(active, working);
    Some(active)
}
