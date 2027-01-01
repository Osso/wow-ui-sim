//! `C_CharacterCreation.GetTrialBoostStartingLevel` and its Glue inputs.

use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
const NAMESPACE: &'static str = "C_CharacterCreation";
const GETTER: &'static str = "GetTrialBoostStartingLevel";

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    update_screen_registration(state)
}

pub fn update_screen_registration(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }

    let is_glue = borrow_state(state)?.screen_kind.is_glue();
    let namespace = ensure_namespace(state, NAMESPACE)?;
    if is_glue {
        table_set_rust_fn_static(state, namespace, GETTER, get_trial_boost_starting_level)?;
    } else {
        table_set(state, Val::Table(namespace), GETTER, Val::Nil);
    }
    Ok(())
}

fn get_trial_boost_starting_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = borrow_state(state)?.trial_boost_level.starting_level();
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}
