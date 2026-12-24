//! Wrath trade window: money entry, acceptance, settlement and the partner's side.
//!
//! Consumers: Wrath `TradeFrame.lua`, `TradeFrame.xml`, `MoneyFrame.lua`.
//! The partner has no client here, so `A_Admin` supplies its offer and acceptance.
//! Server replies wait in the event queue behind `TRADE_SHOW`, so their order is right.

use crate::event::{Event, EventArg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::trade_verbs::{push_accept_update, push_event};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::sim_substates::TradeState;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use sim_inventory::BagItem;

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("AcceptTradeAsTarget", accept_as_target)?
        .set_function("SetTradeTargetItem", set_target_item)?
        .set_function("SetTradeTargetMoney", set_target_money)
}

/// `SetTradeMoney(copper)`. `MoneyInputFrame` reads the offer back on the event,
/// so an unchanged value fires none.
pub(crate) fn set_trade_money(state: &mut LuaState) -> LuaResult<u32> {
    let before = offered_money(state)?;
    crate::lua_api::globals::trade_verbs::set_trade_currency(state)?;
    if offered_money(state)? != before {
        dispatch_event_now(state, "PLAYER_TRADE_MONEY", &[])?;
    }
    Ok(0)
}

fn offered_money(state: &LuaState) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    Ok(sim.active_trade.as_ref().map(|trade| trade.player_money))
}

pub(crate) fn accept_trade(state: &mut LuaState) -> LuaResult<u32> {
    record_acceptance(state, |trade| trade.player_accepted = true)?;
    Ok(0)
}

fn accept_as_target(state: &mut LuaState) -> LuaResult<u32> {
    record_acceptance(state, |trade| trade.target_accepted = true)?;
    Ok(0)
}

fn record_acceptance(state: &mut LuaState, accept: fn(&mut TradeState)) -> LuaResult<()> {
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        sim.active_trade.as_mut().map(|trade| {
            accept(trade);
            (trade.player_accepted, trade.target_accepted)
        })
    };
    let Some((player, target)) = accepted else {
        return Ok(());
    };
    push_accept_update(state, player, target)?;
    if player && target {
        settle(state)?;
    }
    Ok(())
}

/// Both sides accepted: move the partner's offer in and close the window.
fn settle(state: &mut LuaState) -> LuaResult<()> {
    let received = exchange(&mut *borrow_state_mut(state)?);
    let Some(bags) = received else {
        let message = crate::c_api::global_val(state, "ERR_INV_FULL");
        return dispatch_event_now(state, "UI_ERROR_MESSAGE", &[message]);
    };
    for bag in bags {
        crate::c_api::new_items::publish_bag_receipt(state, bag)?;
    }
    push_event(state, "PLAYER_MONEY")?;
    push_event(state, "TRADE_CLOSED")
}

/// The bags that received items, or `None` when the offer does not fit.
fn exchange(sim: &mut SimState) -> Option<Vec<i32>> {
    let trade = sim.active_trade.as_ref()?;
    let incoming: Vec<u32> = trade
        .target_slots
        .into_iter()
        .filter(|&id| id != 0)
        .collect();
    if sim.inventory().free_general_bag_slots().count() < incoming.len() {
        return None;
    }
    let trade = sim.active_trade.take()?;
    // Cursor deposits left the wallet when they entered the offer.
    let owed = trade.player_money.saturating_sub(trade.deposited_money);
    sim.player.money += trade.target_money as i64 - owed as i64;
    let bags = incoming
        .into_iter()
        .filter_map(|item_id| receive(sim, item_id));
    Some(bags.collect())
}

fn receive(sim: &mut SimState, item_id: u32) -> Option<i32> {
    sim.inventory_mut().receive_bag_item(BagItem {
        item_id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    })
}

/// `A_Admin.SetTradeTargetItem(slot, itemID|nil)`.
fn set_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let item_id = Option::<u32>::from_stack(state, 2)?.unwrap_or(0);
    {
        let mut sim = borrow_state_mut(state)?;
        let offer = sim
            .active_trade
            .as_mut()
            .zip(usize::try_from(slot - 1).ok())
            .and_then(|(trade, index)| trade.target_slots.get_mut(index));
        let Some(offer) = offer else {
            return Err(runtime_error("A_Admin.SetTradeTargetItem: no such slot"));
        };
        *offer = item_id;
        sim.events.push(Event {
            name: "TRADE_TARGET_ITEM_CHANGED".to_owned(),
            args: vec![EventArg::Number(f64::from(slot))],
        });
    }
    Ok(0)
}

/// `A_Admin.SetTradeTargetMoney(copper)`.
fn set_target_money(state: &mut LuaState) -> LuaResult<u32> {
    let copper = u64::from(u32::from_stack(state, 1)?);
    match borrow_state_mut(state)?.active_trade.as_mut() {
        Some(trade) => trade.target_money = copper,
        None => return Err(runtime_error("A_Admin.SetTradeTargetMoney: no open trade")),
    }
    push_event(state, "TRADE_MONEY_CHANGED")?;
    Ok(0)
}
