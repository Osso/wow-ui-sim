//! Supplied loot and buyback tooltip lookups.
//!
//! Retail and PTR TooltipInfoDocumentation.lua:172,554 declare these getters.
use crate::c_api::tooltip_getter_args::one_based_index;
use crate::lua_api::globals::currency_data;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_currency;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::LootSlot;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn get_loot_currency(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        return crate::c_api::c_tooltip_info_currency::get_loot_currency(state);
    }
    let index = one_based_index(
        state,
        1,
        "Usage: local data = C_TooltipInfo.GetLootCurrency(slot)",
    )?;
    let currency = {
        let model = borrow_state(state)?;
        index.and_then(|index| match model.loot_slot_at(index) {
            Some(LootSlot::Currency {
                currency_id,
                quantity,
            }) => currency_data::get_currency_by_id(*currency_id).map(|row| (row, *quantity)),
            Some(LootSlot::Item(_) | LootSlot::Coin { .. }) | None => None,
        })
    };
    let Some((currency, quantity)) = currency else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    // The simulator supplies the tooltip quantity directly (R6-B §1(c)).
    let tooltip = tooltip_for_currency(state, currency, Some(quantity));
    state.push(tooltip);
    Ok(1)
}
