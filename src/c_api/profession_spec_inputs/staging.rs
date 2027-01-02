//! INFERRED R88h119: profession specialization editing begins with a per-config
//! baseline of supplied path ranks. StageConfig is idempotent while editing;
//! changes remain visible until the user commits or rolls back that config.
#[cfg(modern_retail_api)]
use super::ProfessionSpecInputs;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::missing_surface::traits::DELVES_COMPANION_CONFIG_ID;
#[cfg(modern_retail_api)]
use sim_combat::c_api::companion_config;
#[cfg(modern_retail_api)]
use sim_items::c_api::profession_spec_inputs::staging::finish_edit;
#[cfg(modern_retail_api)]
use sim_items::c_api::profession_spec_inputs::staging::stage;

#[cfg(modern_retail_api)]
pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // SharedTraitsDocumentation.lua StageConfig/CommitConfig/RollbackConfig
        // Retail/Forever/PTR; original ProfessionsSpecializations OnShow:212.
        table_set_rust_fn_static(state, ns, "StageConfig", stage)?;
        table_set_rust_fn_static(state, ns, "CommitConfig", commit)?;
        table_set_rust_fn_static(state, ns, "RollbackConfig", rollback)?;
    }
    Ok(())
}
#[cfg(modern_retail_api)]
fn commit(state: &mut LuaState) -> LuaResult<u32> {
    if i32::from_stack(state, 1)? == DELVES_COMPANION_CONFIG_ID {
        return companion_config::commit(state);
    }
    #[cfg(feature = "retail-12-1-5")]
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
#[cfg(modern_retail_api)]
fn rollback(state: &mut LuaState) -> LuaResult<u32> {
    if i32::from_stack(state, 1)? == DELVES_COMPANION_CONFIG_ID {
        return companion_config::roll_back(state);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(result) = finish_legacy(state, true)? {
        return Ok(result);
    }
    let config_id = i32::from_stack(state, 1)?;
    if borrow_state(state)?.talents.active_config_id == config_id {
        let dropped = crate::c_api::class_talent_load::roll_back(state)?;
        state.push(Val::Bool(dropped));
        return Ok(1);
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
