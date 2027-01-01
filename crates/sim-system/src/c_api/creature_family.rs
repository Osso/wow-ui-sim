//! The `CreatureFamily` rows (enUS) of the client: names and icons of pet families.
//! See `docs/specs/unit-family-resistance-difficulty.md`.

use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::creature_family::FAMILIES;
pub(crate) use sim_base::c_api::creature_family::by_id;

pub(crate) fn family_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    for (index, family) in FAMILIES.iter().enumerate() {
        let id = Val::Num(f64::from(family.id));
        super::helpers::set_table_array(state, ids, index as i64 + 1, id);
    }
    state.push(ids);
    Ok(1)
}

pub(crate) fn family_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = f64::from_stack(state, 1)?;
    let Some(family) = by_id(id as u32) else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    let name = create_string(state, family.name);
    table_set(state, info, "id", Val::Num(f64::from(family.id)));
    table_set(state, info, "name", name);
    if let Some(icon) = family.icon {
        table_set(state, info, "iconFile", Val::Num(f64::from(icon)));
    }
    Ok(1)
}
