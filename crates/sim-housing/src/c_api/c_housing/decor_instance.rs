//! Placed-decor records and hovered-decor projection for Lua.

use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaResult, vm::state::LuaState};
use serde_json::{Value, json};
#[cfg(modern_retail_api)]
pub use sim_housing_state::placed_decor::PlacedDecor;
pub use sim_housing_state::placed_decor::PlacedDecorState;

// Clean-room 2026-12-20 item 15: all five entries share the same producer.
pub(super) fn register_hover_queries(state: &mut LuaState) -> LuaResult<()> {
    for name in [
        "C_HousingDecor",
        "C_HousingBasicMode",
        "C_HousingExpertMode",
        "C_HousingCustomizeMode",
        "C_HousingCleanupMode",
    ] {
        let ns = ensure_namespace(state, name)?;
        table_set_rust_fn_static(state, ns, "GetHoveredDecorInfo", hovered_info)?;
    }
    Ok(())
}

fn hovered_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.housing.placed_decor.hovered.clone();
    push_info(state, guid)
}

pub(super) fn push_info(state: &mut LuaState, guid: Option<String>) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        let record = guid
            .as_deref()
            .and_then(|guid| sim.housing.placed_decor.find(guid));
        match record {
            Some(record) => {
                let mut value = serde_json::to_value(record)
                    .map_err(|err| rilua::runtime_error(format!("placed decor info: {err}")))?;
                value["canAttachPet"] =
                    json!(sim.housing.pet_attachable_decor_ids.contains(&record.id));
                value
            }
            None => Value::Null,
        }
    };
    let result = allocate_lua_value_from_json(state, &value);
    state.push(result);
    Ok(1)
}
