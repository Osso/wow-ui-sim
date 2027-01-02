//! `C_CreatureInfo.GetCreatureTypeIDs` and `GetCreatureTypeInfo`.
//! See `docs/specs/unit-family-resistance-difficulty.md`.

use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::creature_type::{all, by_id};

pub(crate) fn type_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    for (index, row) in (1..).zip(all()) {
        super::helpers::set_table_array(state, ids, index, Val::Num(f64::from(row.id)));
    }
    state.push(ids);
    Ok(1)
}

pub(crate) fn type_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = f64::from_stack(state, 1)?;
    let Some(row) = by_id(id as u32) else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    let name = create_string(state, row.name);
    table_set(state, info, "id", Val::Num(f64::from(row.id)));
    table_set(state, info, "name", name);
    Ok(1)
}
