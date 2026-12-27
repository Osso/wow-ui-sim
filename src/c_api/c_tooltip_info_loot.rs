//! Supplied loot and buyback tooltip lookups.
//!
//! Retail and PTR TooltipInfoDocumentation.lua:172,554 declare these getters.
use crate::c_api::tooltip_getter_args::{one_based_index, round7_signed};
use crate::lua_api::globals::currency_data;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    tooltip_for_currency, tooltip_for_item_context, tooltip_for_item_context_with_sell_price,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::LootSlot;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetLootItem", get_loot_item)?;
    // Round 6-B §1: Retail, PTR and Forever decode the currency reader.
    table_set_rust_fn_static(state, namespace, "GetLootCurrency", get_loot_currency)?;
    table_set_rust_fn_static(state, namespace, "GetLootRollItem", get_loot_roll_item)?;
    table_set_rust_fn_static(state, namespace, "GetBuybackItem", get_buyback_item)
}

/// WM97 DQ7: select the current roll by signed ID and submit its stored descriptor.
fn get_loot_roll_item(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = round7_signed(
        state,
        1,
        "Usage: local data = C_TooltipInfo.GetLootRollItem(id)",
    )?;
    let descriptor = {
        let model = borrow_state(state)?;
        model
            .world
            .loot_rolls
            .get(&roll_id)
            .and_then(|roll| roll.descriptor.clone())
    };
    let Some(descriptor) = descriptor else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let player_level = {
        let model = borrow_state(state)?;
        let player = &model.player;
        if player.effective_level != 0 {
            player.effective_level
        } else {
            player.level
        }
    };
    let item = descriptor
        .resolve(&*borrow_state(state)?, player_level)
        .map_err(|error| rilua::runtime_error(format!("C_TooltipInfo.GetLootRollItem: {error}")))?;
    let tooltip =
        tooltip_for_item_context_with_sell_price(state, descriptor.item_id, item.as_ref());
    state.push(tooltip);
    Ok(1)
}

fn get_loot_item(state: &mut LuaState) -> LuaResult<u32> {
    // Round 6-B §1(a): the loot getters share the buyback one-based index reader.
    // The bound is the live loot slot count, so slot 0 and every slot at or past
    // the count share the miss arm.
    let index = one_based_index(
        state,
        1,
        "Usage: local data = C_TooltipInfo.GetLootItem(slot)",
    )?;
    let item_id = {
        let model = borrow_state(state)?;
        index.and_then(|index| match model.loot_slot_at(index) {
            Some(LootSlot::Item(item)) => Some(item.item_id),
            Some(LootSlot::Currency { .. } | LootSlot::Coin { .. }) | None => None,
        })
    };
    // Round 6-B §1(b): an entry whose item identity is empty is one of the
    // loot-item reader's miss conditions. INFERRED: an empty identity is id 0.
    let Some(item_id) = item_id.filter(|item_id| *item_id != 0) else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let item = borrow_state(state)?.item_info(item_id);
    let tooltip = tooltip_for_item_context(state, item_id, item);
    state.push(tooltip);
    Ok(1)
}

fn get_loot_currency(state: &mut LuaState) -> LuaResult<u32> {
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

fn get_buyback_item(state: &mut LuaState) -> LuaResult<u32> {
    // Round 6 §GetBuybackItem(a): one-based, subtract-then-truncate index. Index 0
    // and every index at or past the live buyback count share the miss arm.
    let index = one_based_index(
        state,
        1,
        "Usage: local data = C_TooltipInfo.GetBuybackItem(index)",
    )?;
    let bought = {
        let model = borrow_state(state)?;
        index
            .and_then(|index| model.merchant_buyback_items.get(index))
            .and_then(|entry| Some((entry.item_id, model.item_info(entry.item_id)?)))
    };
    // Round 6 §GetBuybackItem(b): an unresolvable item is one of the same-arm
    // miss conditions, so a supplied entry never publishes an empty tooltip.
    let Some((item_id, item)) = bought else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let tooltip = tooltip_for_item_context(state, item_id, Some(item));
    state.push(tooltip);
    Ok(1)
}
