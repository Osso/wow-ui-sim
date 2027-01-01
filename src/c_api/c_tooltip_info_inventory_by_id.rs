use crate::c_api::tooltip_data::unknown_getter_failure;
use crate::c_api::tooltip_getter_args::signed;
use crate::lua_api::globals::missing_surface::tooltip_info::name_by_guid;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_owned_item_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_items::c_api::c_tooltip_info_inventory_by_id::USAGE;
use sim_items::c_api::c_tooltip_info_inventory_by_id::find_instance;
pub(crate) use sim_items::c_api::c_tooltip_info_inventory_by_id::register_admin;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetInventoryItemByID",
        get_inventory_item_by_id,
    )
}

fn get_inventory_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = signed(state, 1, USAGE)?;
    let Ok(item_id) = u32::try_from(item_id) else {
        return unknown_getter_failure();
    };
    let Some(instance) = find_instance(state, item_id) else {
        return unknown_getter_failure();
    };
    let Some(item) = borrow_state(state)?.item_info(item_id) else {
        return unknown_getter_failure();
    };
    let tooltip = tooltip_for_owned_item_context(state, item_id, Some(item), &instance.owned);
    if let Some(guid) = instance.guid {
        name_by_guid(state, tooltip, &guid);
    }
    state.push(tooltip);
    Ok(1)
}
