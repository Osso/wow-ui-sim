//! Integer fields in the original Retail v1 custom-set importer.

use crate::lua_api::methods::create_table;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::is_active_retail_12_1_5() {
        return Ok(());
    }
    // Retail TransmogDocumentation.lua:26–38.
    super::register_namespace_function_from_r88y(
        state,
        "C_Transmog",
        "ExtractTransmogIDList",
        extract_ids,
    )
}

fn extract_ids(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    let ids = text
        .split(',')
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.unwrap_or_default().into_iter().enumerate() {
        super::helpers::set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}
