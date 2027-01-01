//! Glue-only members of Retail, PTR and Forever: camera steps, the paid-service flag, random
//! names and the auxiliary models.

use super::random_names;
use crate::c_api::permanent_shims::character_create_aux_models;
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_housing::c_api::c_character_creation::modern_glue::MEMBERS;

pub(super) fn update_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    let members = [
        MEMBERS,
        random_names::MEMBERS,
        character_create_aux_models::MEMBERS,
    ];
    for &(name, function) in members.into_iter().flatten() {
        if is_glue {
            table_set_rust_fn_static(state, namespace, name, function)?;
        } else {
            table_set_static(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}
