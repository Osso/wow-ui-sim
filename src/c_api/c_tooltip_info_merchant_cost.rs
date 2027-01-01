//! `C_TooltipInfo.GetMerchantCostItem(slot, costIndex)`.
//!
//! Evidence: decomp Round 6 §2, Retail 12.1.5 (70688). The callback reads two
//! `luaIndex` arguments and selects one entry of the merchant offer's
//! extended-cost record. The selectable sequence is the record's surviving item
//! costs first, then its surviving currency costs, so `costIndex` is a
//! zero-based ordinal over that sequence and not a record position.
//!
//! The same stored offer and extended-cost inputs feed the Retail and Forever
//! getter. Forever's argument conversion follows R88n.8.

use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_cost_currency;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_items::c_api::c_tooltip_info_merchant_cost::MerchantCost;
use sim_items::c_api::c_tooltip_info_merchant_cost::USAGE;
use sim_items::c_api::c_tooltip_info_merchant_cost::emulated_missing_tooltip;
use sim_items::c_api::c_tooltip_info_merchant_cost::select_cost;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMerchantCostItem",
        get_merchant_cost_item,
    )
}

fn get_merchant_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = one_based_index(state, 1, USAGE)?;
    let cost_index = one_based_index(state, 2, USAGE)?;
    let selected = match (slot, cost_index) {
        (Some(slot), Some(cost_index)) => select_cost(state, slot, cost_index),
        _ => None,
    };
    match selected {
        Some(MerchantCost::Item(item_id, item)) => {
            let tooltip = tooltip_for_item_context(state, item_id, Some(item));
            state.push(tooltip);
            Ok(1)
        }
        // INFERRED: Forever uses the Retail currency-cost producer for this supplied ID.
        Some(MerchantCost::Currency(currency_id)) => {
            let tooltip = tooltip_for_cost_currency(state, currency_id)?;
            state.push(tooltip);
            Ok(1)
        }
        None => emulated_missing_tooltip(),
    }
}
