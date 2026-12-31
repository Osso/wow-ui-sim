//! Item set membership and names from the ItemSparse and ItemSet records of the client.

use crate::lua_api::methods::{create_string, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::item_set_table::item_set;

/// `ItemSparse.ItemSet` of the active client; items outside a set have no ID.
pub(crate) fn item_set_id(item_id: u32) -> Option<u32> {
    Some(crate::items::item_set(item_id)).filter(|&set| set != 0)
}

fn parse_set_id(state: &LuaState, value: Val) -> Option<i32> {
    match value {
        Val::Num(number)
            if number.is_finite() && number >= i32::MIN as f64 && number <= i32::MAX as f64 =>
        {
            Some(number as i32)
        }
        Val::Str(_) => val_to_string(state, value)?
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(|number| {
                (number.is_finite() && number >= i32::MIN as f64 && number <= i32::MAX as f64)
                    .then_some(number as i32)
            }),
        _ => None,
    }
}

pub(super) fn get_item_set_info(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let set_id = parse_set_id(state, value)
        .ok_or_else(|| runtime_error("C_Item.GetItemSetInfo: expected setID"))?;
    let set = u32::try_from(set_id).ok().and_then(item_set);
    let result = set.map_or(Val::Nil, |set| create_string(state, set.name));
    state.push(result);
    Ok(1)
}
