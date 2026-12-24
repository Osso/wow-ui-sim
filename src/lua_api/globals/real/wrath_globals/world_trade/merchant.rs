//! Wrath merchant globals over the merchant offer, cursor and purchase model.
//!
//! Consumers: Wrath `MerchantFrame.lua`, `MerchantFrame.xml`, `ContainerFrame.lua`.

use super::super::flag;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::cursor_presentation::{BUY, UNABLE_BUY, display};
use crate::lua_api::globals::real::merchant_purchases::{
    Cost, affordable, costs, offer, sell_cursor_item,
};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::{MerchantCostRecord, SimState};
use crate::lua_api::state_types::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Wrath honor and arena points are currencies of the offer cost. INFERRED.
const HONOR_CURRENCY: u32 = 1901;
const ARENA_CURRENCY: u32 = 1900;

pub(super) fn can_merchant_repair(state: &mut LuaState) -> LuaResult<u32> {
    let can_repair = {
        let sim = borrow_state(state)?;
        sim.merchant_frame_open && sim.merchant_repair_capable
    };
    state.push(flag(can_repair));
    Ok(1)
}

fn offer_at(state: &LuaState, index: i64) -> LuaResult<Option<(u32, MerchantCostRecord)>> {
    let sim = borrow_state(state)?;
    Ok(offer(&sim, index).map(|(_, item_id, record)| (item_id, record)))
}

/// name, texture, price, quantity, numAvailable, isUsable, extendedCost.
pub(super) fn get_merchant_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let Some((item_id, record)) = offer_at(state, index)? else {
        return Ok(0);
    };
    let Some(item) = borrow_state(state)?.item_info(item_id) else {
        return Ok(0);
    };
    let name = create_string(state, item.name);
    state.push(name);
    state.push(Val::Num(f64::from(item.icon_file_data_id)));
    state.push(Val::Num(record.price as f64));
    // The offer model has one item per purchase and unlimited stock.
    state.push(Val::Num(1.0));
    state.push(Val::Num(-1.0));
    state.push(flag(true));
    state.push(flag(!costs(&record).is_empty()));
    Ok(7)
}

/// honorPoints, arenaPoints, itemCount.
pub(super) fn get_merchant_item_cost_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let costs = offer_at(state, index)?.map_or_else(Vec::new, |(_, record)| costs(&record));
    for currency in [HONOR_CURRENCY, ARENA_CURRENCY] {
        state.push(Val::Num(f64::from(currency_cost(&costs, currency))));
    }
    state.push(Val::Num(item_costs(&costs).count() as f64));
    Ok(3)
}

fn currency_cost(costs: &[Cost], currency: u32) -> u32 {
    costs
        .iter()
        .filter_map(|cost| match *cost {
            Cost::Currency(id, amount) if id == currency => Some(amount),
            _ => None,
        })
        .sum()
}

fn item_costs(costs: &[Cost]) -> impl Iterator<Item = (u32, u32)> + '_ {
    costs.iter().filter_map(|cost| match *cost {
        Cost::Item(item_id, count) => Some((item_id, count)),
        Cost::Currency(..) => None,
    })
}

/// texture, value, link of one item cost.
pub(super) fn get_merchant_item_cost_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let ordinal = i64::from_stack(state, 2)?;
    let cost = offer_at(state, index)?.and_then(|(_, record)| {
        let ordinal = usize::try_from(ordinal.checked_sub(1)?).ok()?;
        item_costs(&costs(&record)).nth(ordinal)
    });
    let Some((item_id, count)) = cost else {
        return Ok(0);
    };
    let (icon, link) = {
        let sim = borrow_state(state)?;
        let link = crate::c_api::item_spell::item_link_for_id(&sim, item_id);
        (sim.item_icon(item_id).unwrap_or(0), link)
    };
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(f64::from(count)));
    let link = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(link);
    Ok(3)
}

/// A held bag item is sold. Otherwise an offer goes on the cursor, and index 0
/// (a drop on the merchant window) clears a held offer.
pub(super) fn pickup_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i64>::from_stack(state, 1)?.unwrap_or(0);
    if holds_bag_item(&*borrow_state(state)?) {
        return sell_cursor_item(state);
    }
    let item_id = offer_at(state, index)?.map(|(item_id, _)| item_id);
    let Some((item_id, row)) = item_id.zip(u32::try_from(index).ok()) else {
        cursor_model::clear_merchant(state)?;
        return Ok(0);
    };
    let cursor = CursorInfo::Item {
        owned_identity: None,
        item_id,
        stack_count: 1,
        origin: CursorItemOrigin::Merchant { index: row },
        applied_transmog: None,
    };
    cursor_model::place_merchant(state, cursor)?;
    Ok(0)
}

fn holds_bag_item(sim: &SimState) -> bool {
    matches!(
        sim.cursor_item,
        Some(CursorInfo::Item {
            origin: CursorItemOrigin::Bag { .. },
            ..
        })
    )
}

pub(super) fn show_merchant_sell_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let selector = {
        let sim = borrow_state(state)?;
        offer(&sim, index).map(|(_, _, record)| {
            let can_buy = affordable(&sim, record.price, &costs(&record), 1);
            if can_buy { BUY } else { UNABLE_BUY }
        })
    };
    if let Some(selector) = selector {
        display(state, selector)?;
    }
    Ok(0)
}

pub(super) fn show_container_sell_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let slot = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    if sells(&*borrow_state(state)?, slot) {
        display(state, BUY)?;
    }
    Ok(0)
}

fn sells(sim: &SimState, slot: (i32, i32)) -> bool {
    sim.merchant_frame_open
        && sim
            .bag_items
            .get(&slot)
            .and_then(|item| sim.item_info(item.item_id))
            .is_some_and(|item| item.sell_price > 0)
}
