//! The end of an edit of the trait config of the Delves companion.

use super::class_talent_load::send_whole_tree;
use crate::lua_api::globals::missing_surface::traits::trait_tree_id_for_saved;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::missing_surface::traits::{
    DELVES_COMPANION_CONFIG_ID, edit_config,
};

/// `C_Traits.CommitConfig`. False without staged changes.
pub fn commit(state: &mut LuaState) -> LuaResult<u32> {
    let config = DELVES_COMPANION_CONFIG_ID;
    let committed = edit_config(&mut *borrow_state_mut(state)?, config, |sim| {
        let has_changes = sim.talents.has_staged_changes(config);
        if has_changes {
            sim.talents.commit_active_config();
        }
        has_changes
    });
    if committed {
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(config.into())])?;
    }
    state.push(Val::Bool(committed));
    Ok(1)
}

/// `C_Traits.RollbackConfig`, with the events of each rollback (clean room answer 506).
pub fn roll_back(state: &mut LuaState) -> LuaResult<u32> {
    let config = DELVES_COMPANION_CONFIG_ID;
    let dropped = edit_config(&mut *borrow_state_mut(state)?, config, |sim| {
        sim.talents.drop_staged_changes()
    });
    if dropped {
        let tree = trait_tree_id_for_saved(state, config);
        send_whole_tree(state, tree)?;
    }
    state.push(Val::Bool(dropped));
    Ok(1)
}
