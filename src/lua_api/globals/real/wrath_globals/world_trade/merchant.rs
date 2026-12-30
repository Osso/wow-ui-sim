//! Wrath merchant globals over the merchant offer and purchase model.
//!
//! Consumers: Wrath `MerchantFrame.lua`, `MerchantFrame.xml`, `ContainerFrame.lua`.

use super::super::flag;
use crate::c_api::container_purchase::live_purchase;
use crate::c_api::container_purchase_args::read_optional_equipped;
use crate::lua_api::globals::real::cursor_presentation::{BUY, UNABLE_BUY, display};
use crate::lua_api::globals::real::merchant_purchases::{
    Cost, affordable, costs, currency_amount, describe_cost, offer,
};
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::{MerchantCostRecord, SimState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Wrath honor and arena points are currencies of the offer cost. INFERRED.
const HONOR_CURRENCY: u32 = 1901;
const ARENA_CURRENCY: u32 = 1900;
/// The most points a character can have. INFERRED from Wrath 3.3; the refund dialog compares with it.
const HONOR_LIMIT: u32 = 75_000;
const ARENA_LIMIT: u32 = 10_000;

/// honorPoints, maxHonorPoints.
pub(super) fn get_honor_currency(state: &mut LuaState) -> LuaResult<u32> {
    push_points(state, HONOR_CURRENCY, HONOR_LIMIT)
}

/// arenaPoints, maxArenaPoints.
pub(super) fn get_arena_currency(state: &mut LuaState) -> LuaResult<u32> {
    push_points(state, ARENA_CURRENCY, ARENA_LIMIT)
}

fn push_points(state: &mut LuaState, currency: u32, limit: u32) -> LuaResult<u32> {
    let points = currency_amount(&*borrow_state(state)?, currency);
    state.push(Val::Num(points as f64));
    state.push(Val::Num(f64::from(limit)));
    Ok(2)
}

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
    push_texture(state, item.icon_file_data_id);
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
    push_item_cost(state, cost)
}

fn push_item_cost(state: &mut LuaState, cost: Option<(u32, u32)>) -> LuaResult<u32> {
    let Some((item_id, count)) = cost else {
        return Ok(0);
    };
    let shown = describe_cost(state, Cost::Item(item_id, count))?;
    push_texture(state, shown.icon);
    state.push(Val::Num(f64::from(shown.count)));
    let link = shown.link;
    let link = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(link);
    Ok(3)
}

const PURCHASE_USAGE: &str =
    "Usage: GetContainerItemPurchaseInfo(containerIndex, slotIndex [, isEquipped])";
const PURCHASE_ITEM_USAGE: &str =
    "Usage: GetContainerItemPurchaseItem(containerIndex, slotIndex, itemIndex [, isEquipped])";

/// money, honorPoints, arenaPoints, itemCount, refundSec.
pub(super) fn get_container_item_purchase_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_optional_equipped(state, 3, PURCHASE_USAGE)?;
    let values = live_purchase(&*borrow_state(state)?, slot).map(|(_, record, seconds)| {
        let paid = |currency| {
            let amounts = record.currencies.iter();
            let amounts = amounts.filter(|(id, _)| *id == currency);
            amounts.map(|&(_, amount)| f64::from(amount)).sum::<f64>()
        };
        [
            record.money as f64,
            paid(HONOR_CURRENCY),
            paid(ARENA_CURRENCY),
            record.items.len() as f64,
            seconds as f64,
        ]
    });
    let Some(values) = values else {
        return Ok(0);
    };
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(5)
}

/// texture, quantity, link of one paid item.
pub(super) fn get_container_item_purchase_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_optional_equipped(state, 4, PURCHASE_ITEM_USAGE)?;
    let ordinal = i64::from_stack(state, 3)?;
    let paid = live_purchase(&*borrow_state(state)?, slot).and_then(|(_, record, _)| {
        let ordinal = usize::try_from(ordinal.checked_sub(1)?).ok()?;
        record.items.get(ordinal).copied()
    });
    push_item_cost(state, paid)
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
