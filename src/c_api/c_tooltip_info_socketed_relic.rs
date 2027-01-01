//! WM97 DQ4 + WM104: viewed-artifact socket selection for `GetSocketedRelic`.
//!
//! Retail and PTR `TooltipInfoDocumentation.lua:1012` declare this getter.
//! Native evidence is Retail 12.1.5 (70688); catalog and relic data are 70391.

use crate::c_api::item_descriptor;
use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_socketed_relic_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_items::c_api::c_tooltip_info_socketed_relic::API_NAME;
use sim_items::c_api::c_tooltip_info_socketed_relic::USAGE;
use sim_items::c_api::c_tooltip_info_socketed_relic::emulated_missing_tooltip;
use sim_items::c_api::c_tooltip_info_socketed_relic::player_level;
use sim_items::c_api::c_tooltip_info_socketed_relic::select_socket;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetSocketedRelic", get_socketed_relic)
}

fn get_socketed_relic(state: &mut LuaState) -> LuaResult<u32> {
    let slot = one_based_index(state, 1, USAGE)?;
    let Some(descriptor) = slot.map_or(Ok(None), |slot| select_socket(state, slot))? else {
        return emulated_missing_tooltip();
    };
    let player_level = player_level(state)?;
    let item = descriptor
        .resolve(&*borrow_state(state)?, player_level)
        .map_err(|error| rilua::runtime_error(format!("{API_NAME}: {error}")))?;
    let Some(item) = item else {
        return emulated_missing_tooltip();
    };
    let relic = item_descriptor::relic_metadata(item.gem_properties, i32::from(item.item_level))
        .map_err(|error| rilua::runtime_error(format!("{API_NAME}: {error}")))?;
    let tooltip = match relic {
        Some(relic) => {
            tooltip_for_socketed_relic_context(state, descriptor.item_id, &item, &relic)?
        }
        None => crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context(
            state,
            descriptor.item_id,
            Some(&item),
        ),
    };
    state.push(tooltip);
    Ok(1)
}
