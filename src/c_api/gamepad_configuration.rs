// C_GamePad.GetAllConfigIDs: GamePadDocumentation.lua:117.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use super::gamepad_runtime::read_input;
use super::gamepad_runtime::register_methods;
use crate::c_api::helpers::set_table_array;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_table, create_table_with_fields};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(
    Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ConfigId {
    #[serde(rename = "vendorID")]
    pub(crate) vendor_id: Option<u32>,
    #[serde(rename = "productID")]
    pub(crate) product_id: Option<u32>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let records = read_input(state)?;
    borrow_state_mut(state)?.gamepad_configuration_ids = records;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::gamepad_runtime::register(state)?;
    register_methods(
        state,
        "C_GamePad",
        &[("GetAllConfigIDs", configuration_ids)],
    )
}

fn configuration_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?.gamepad_configuration_ids.clone();
    let result = create_table(state);
    for (index, id) in ids.iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                (
                    "vendorID",
                    id.vendor_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))),
                ),
                (
                    "productID",
                    id.product_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))),
                ),
            ],
        );
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}
