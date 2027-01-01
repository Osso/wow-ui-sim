//! `IsCharacterVASLocked`, which the character list of every client with a glue
//! screen calls for each row. Glue-only exposure is INFERRED.

use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const NAME: &str = "IsCharacterVASLocked";

pub fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    if is_glue {
        table_set_rust_fn_static(state, state.global, NAME, is_character_vas_locked)
    } else {
        table_set_static(state, Val::Table(state.global), NAME, Val::Nil);
        Ok(())
    }
}

/// The simulator has no pending paid services, so no character is locked by one.
fn is_character_vas_locked(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
