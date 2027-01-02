//! Retail item-context lookup with AllowedWhenUntainted authentication.
//! Argument 3 follows R88au.2; argument 4 follows R88au-a.

use super::ItemTooltipContext;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context_with_sell_price;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_items::c_api::c_tooltip_info_item_context::authenticate_arguments;
use sim_items::c_api::c_tooltip_info_item_context::parse_item_id;
use sim_items::c_api::c_tooltip_info_item_context::parse_optional_item_context;
use sim_items::c_api::c_tooltip_info_item_context::parse_optional_treasure_level;
use sim_items::c_api::c_tooltip_info_item_context::select_item;

/// Publish only into the existing, globally rooted namespace.
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetItemByID", get_item_by_id)
}

fn get_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let arguments = authenticate_arguments(state)?;
    let key = ItemTooltipContext {
        item_id: parse_item_id(state, arguments[0])?,
        item_context: parse_optional_item_context(state, arguments[2], 3)?,
        treasure_context_level: parse_optional_treasure_level(state, arguments[3], 4)?,
    };
    // Quality is authenticated above, then ignored just as in the prior producer.
    let catalog_item_missing = borrow_state(state)?.item_info(key.item_id).is_none();
    let item = select_item(state, key)?;
    let tooltip = if catalog_item_missing {
        crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_missing_item_by_id(
            state,
        )
    } else {
        tooltip_for_item_context_with_sell_price(state, key.item_id, item.as_ref())
    };
    state.push(tooltip);
    Ok(1)
}
