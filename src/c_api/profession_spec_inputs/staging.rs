//! INFERRED R88h119: profession specialization editing begins with a per-config
//! baseline of supplied path ranks. StageConfig is idempotent while editing;
//! changes remain visible until the user commits or rolls back that config.
use super::ProfessionSpecInputs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::FromStack;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use std::collections::HashMap;

type Ranks = HashMap<i32, i32>;
impl ProfessionSpecInputs {
    fn current_ranks(&self, config: i32) -> Ranks {
        self.path_ranks_by_config
            .iter()
            .filter_map(|(&(path, id), ranks)| (id == config).then_some((path, ranks.current)))
            .collect()
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn has_config(&self, config: i32) -> bool {
        self.trait_config_ids.contains(&config)
            || self
                .skill_lines
                .iter()
                .any(|entry| entry.config_id == config)
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn stage(&mut self, config: i32) -> bool {
        if !self.has_config(config) {
            return false;
        }
        if !self.staged_baselines.contains_key(&config) {
            let ranks = self.current_ranks(config);
            self.staged_baselines.insert(config, ranks);
        }
        true
    }
    pub(crate) fn has_staged_path_changes(&self, config: i32) -> Option<bool> {
        self.staged_baselines
            .get(&config)
            .map(|baseline| *baseline != self.current_ranks(config))
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub(crate) fn can_refund_path(&self, path: i32, config: i32) -> bool {
        let Some(baseline) = self.staged_baselines.get(&config) else {
            return false;
        };
        self.path_ranks_by_config
            .get(&(path, config))
            .is_some_and(|ranks| ranks.current > baseline.get(&path).copied().unwrap_or_default())
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn commit(&mut self, config: i32) -> bool {
        if !self.staged_baselines.contains_key(&config) {
            return false;
        }
        let current = self.current_ranks(config);
        self.staged_baselines.insert(config, current);
        true
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn rollback(&mut self, config: i32) -> bool {
        let Some(baseline) = self.staged_baselines.get(&config) else {
            return false;
        };
        for (&(path, id), ranks) in &mut self.path_ranks_by_config {
            if id == config {
                ranks.current = baseline.get(&path).copied().unwrap_or(0);
            }
        }
        true
    }
}

pub(crate) fn register(_state: &mut LuaState, _ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // SharedTraitsDocumentation.lua StageConfig/CommitConfig/RollbackConfig
        // Retail/Forever/PTR; original ProfessionsSpecializations OnShow:212.
        table_set_rust_fn_static(_state, _ns, "StageConfig", stage)?;
        table_set_rust_fn_static(_state, _ns, "CommitConfig", commit)?;
        table_set_rust_fn_static(_state, _ns, "RollbackConfig", rollback)?;
    }
    Ok(())
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn stage(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<i32>::from_stack(state, 1)?;
    let success = match id {
        Some(id) => borrow_state_mut(state)?.profession_spec_inputs.stage(id),
        None => false,
    };
    state.push(Val::Bool(success));
    Ok(1)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn finish_edit(
    state: &mut LuaState,
    update: fn(&mut ProfessionSpecInputs, i32) -> bool,
) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let success = update(&mut borrow_state_mut(state)?.profession_spec_inputs, id);
    if success {
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(f64::from(id))])?;
    }
    state.push(Val::Bool(success));
    Ok(1)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn commit(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-retail")]
    {
        let config_id = i32::from_stack(state, 1)?;
        let combat_config = borrow_state_mut(state)?.talents.is_active_config(config_id);
        if combat_config {
            return crate::c_api::class_talent_commit::commit_active_trait_config(state);
        }
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(result) = finish_legacy(state, false)? {
        return Ok(result);
    }
    finish_edit(state, ProfessionSpecInputs::commit)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn rollback(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wowforever")]
    if let Some(result) = finish_legacy(state, true)? {
        return Ok(result);
    }
    finish_edit(state, ProfessionSpecInputs::rollback)
}

#[cfg(feature = "client-wowforever")]
fn finish_legacy(state: &mut LuaState, rollback: bool) -> LuaResult<Option<u32>> {
    let config = i32::from_stack(state, 1)?;
    if crate::c_api::forever_talents::legacy_tree(config as u32) {
        return crate::c_api::forever_talents::legacy_reset::finish(state, config, rollback)
            .map(Some);
    }
    Ok(None)
}
