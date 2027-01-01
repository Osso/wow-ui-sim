//! Trade UI verbs that drive `SimState.active_trade` and dispatch
//! `TRADE_*` events.
//!
//! Migrates 5 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `InitiateTrade(unit)`       — open a trade with `unit`; fires
//!                                    `TRADE_SHOW`. No-op when already
//!                                    trading.
//! - `AcceptTrade()`             — flag player-accepted. When both sides
//!                                    accept, finalize: clear `active_trade`
//!                                    and fire `TRADE_CLOSED`.
//!                                    Fires `TRADE_ACCEPT_UPDATE` on every
//!                                    accept click.
//! - `CancelTrade()`             — close the trade; fire `TRADE_CLOSED`.
//! - `SetTradeCurrency(copper)`  — set player_money.
//! - `SetCursorItemSlot(slot)`   — if cursor carries an Item, move it to
//!                                    player_slots[slot-1]; otherwise
//!                                    silent no-op.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::{cursor_hold, ensure_namespace};
use crate::event::{Event, EventArg};
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::sim_substates::TradeBagOffer;
use crate::lua_api::state::{CursorItemOrigin, SimState, TradeState};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_inventory::BagItem;
use std::collections::{BTreeMap, BTreeSet};

const TRADE_SLOTS: usize = 7;

/// The partner has no client here, so `A_Admin` supplies its offer.
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetTradeTargetItem", set_target_item)?
        .set_function("SetTradeTargetMoney", set_target_money)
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

/// Queue a server reply. `client_events` delivers it at the next timer pass.
pub(super) fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push_simple(name);
    Ok(())
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_u64(state: &mut LuaState, index: i32) -> Option<u64> {
    match stack_val(state, index) {
        Val::Num(n) if n >= 0.0 => Some(n as u64),
        _ => None,
    }
}

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

/// `InitiateTrade(unit)` — open a trade. Silent no-op when already trading.
fn initiate_trade(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = required_string(state, 1) else {
        return Ok(0);
    };
    let token = unit.to_ascii_lowercase();
    let target = resolve_trade_partner_name(state, &token, unit)?;
    {
        let mut st = borrow_state_mut(state)?;
        if st.active_trade.is_some() {
            return Ok(0);
        }
        let target_guid = existing_guid_for_unit(&st, &token);
        st.open_trade(TradeState {
            target,
            target_guid,
            ..TradeState::default()
        });
    }
    push_event(state, "TRADE_SHOW")?;
    Ok(0)
}

// INFERRED (R88h132): bind the NPC alias to the initiating unit's name
// when the request starts, not to the current selection at render time.
fn resolve_trade_partner_name(
    state: &mut LuaState,
    token: &str,
    supplied: String,
) -> LuaResult<String> {
    if token == "npc" {
        return Ok(supplied);
    }
    let name = super::group_queries::unit_name_for(state, token)?;
    Ok(name.unwrap_or(supplied))
}

/// `AcceptTrade()` — flag player-accepted. Fires `TRADE_ACCEPT_UPDATE`;
/// finalizes when both sides accept, firing `TRADE_CLOSED`.
fn accept_trade(state: &mut LuaState) -> LuaResult<u32> {
    let target_accepted = {
        let mut st = borrow_state_mut(state)?;
        let Some(trade) = st.active_trade.as_mut() else {
            return Ok(0);
        };
        trade.player_accepted = true;
        let target_accepted = trade.target_accepted;
        if target_accepted {
            st.close_trade();
        }
        target_accepted
    };
    push_accept_update(state, true, target_accepted)?;
    if target_accepted {
        crate::c_api::owned_stock::publish_owned_counts(state)?;
        push_event(state, "TRADE_CLOSED")?;
    }
    Ok(0)
}

pub(super) fn push_accept_update(
    state: &mut LuaState,
    player: bool,
    target: bool,
) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(Event {
        name: "TRADE_ACCEPT_UPDATE".to_owned(),
        args: vec![
            EventArg::Number(f64::from(u8::from(player))),
            EventArg::Number(f64::from(u8::from(target))),
        ],
    });
    Ok(())
}

/// `CancelTrade()` — close the trade window. Fires `TRADE_CLOSED`.
fn cancel_trade(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.player_requests.trade_request = None;
    let rollback = rollback_trade(&mut *borrow_state_mut(state)?);
    if let Some(bags) = rollback {
        crate::c_api::new_items::publish_bag_receipts(state, bags)?;
        push_event(state, "TRADE_CLOSED")?;
    }
    Ok(0)
}

/// Plan all returns first: prefer original slots, then vacant general bag slots.
fn rollback_trade(sim: &mut SimState) -> Option<BTreeSet<i32>> {
    let trade = sim.active_trade.as_ref()?;
    let plan = plan_trade_returns(sim, trade)?;
    let deposited = trade.deposited_money;
    let mut bags = BTreeSet::new();
    for (destination, item) in plan {
        sim.inventory_mut().insert_new_bag_item(destination, item);
        bags.insert(destination.0);
    }
    refund_trade_money(sim, deposited);
    sim.close_trade();
    Some(bags)
}

fn plan_trade_returns(sim: &SimState, trade: &TradeState) -> Option<BTreeMap<(i32, i32), BagItem>> {
    let mut plan = BTreeMap::<_, BagItem>::new();
    let mut displaced = Vec::new();
    for offer in trade.bag_offers.iter().flatten() {
        let previous = plan
            .get(&offer.source)
            .or_else(|| sim.bag_items.get(&offer.source));
        match previous {
            None => {
                plan.insert(offer.source, offer.item.clone());
            }
            Some(previous) => {
                if let Some(restored) = rejoin_split_stack(sim, previous, &offer.item) {
                    plan.insert(offer.source, restored);
                } else {
                    displaced.push(offer.item.clone());
                }
            }
        }
    }
    let free = free_slots_for_plan(sim, &plan, displaced.len())?;
    plan.extend(free.into_iter().zip(displaced));
    Some(plan)
}

fn free_slots_for_plan(
    sim: &SimState,
    plan: &BTreeMap<(i32, i32), BagItem>,
    needed: usize,
) -> Option<Vec<(i32, i32)>> {
    let free: Vec<_> = sim
        .inventory()
        .free_general_bag_slots()
        .filter(|slot| !plan.contains_key(slot))
        .take(needed)
        .collect();
    (free.len() == needed).then_some(free)
}

/// The source stack with its split part back, if both belong together.
pub(crate) fn rejoin_split_stack(
    sim: &SimState,
    original: &BagItem,
    offered: &BagItem,
) -> Option<BagItem> {
    if offered.owned_identity.is_some()
        || original.item_id != offered.item_id
        || original.hyperlink != offered.hyperlink
        || original.applied_transmog != offered.applied_transmog
        || original.durability != offered.durability
    {
        return None;
    }
    let count = original.stack_count.checked_add(offered.stack_count)?;
    let maximum = sim.item_info(original.item_id)?.stackable;
    if u32::try_from(count).ok()? > maximum {
        return None;
    }
    Some(BagItem {
        stack_count: count,
        ..original.clone()
    })
}

fn close_trade(state: &mut LuaState) -> LuaResult<u32> {
    let rollback = rollback_trade(&mut *borrow_state_mut(state)?);
    crate::c_api::new_items::publish_bag_receipts(state, rollback.into_iter().flatten())?;
    Ok(0)
}

/// `SetTradeCurrency(copper)` — set player money. Silent no-op without
/// a trade open.
pub(crate) fn set_trade_currency(state: &mut LuaState) -> LuaResult<u32> {
    let Some(money) = stack_u64(state, 1) else {
        return Ok(0);
    };
    let mut st = borrow_state_mut(state)?;
    if let Some(trade) = st.active_trade.as_mut() {
        trade.player_money = money;
        let refund = trade.deposited_money.saturating_sub(money);
        trade.deposited_money -= refund;
        refund_trade_money(&mut st, refund);
    }
    Ok(0)
}

// INFERRED (R88h210): Retail TradeFrame validates the whole offer against
// GetMoney() - GetCursorMoney(). Include custody without crediting the wallet.
pub(super) fn retail_trade_money_reservations(sim: &SimState) -> f64 {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.uses_retail_model() {
        return 0.0;
    }
    let Some(trade) = &sim.active_trade else {
        return 0.0;
    };
    let cursor = match sim.cursor_item {
        Some(CursorInfo::Money { copper }) => copper,
        _ => 0,
    };
    trade.deposited_money as f64 + cursor as f64
}

fn refund_trade_money(sim: &mut SimState, copper: u64) {
    if copper != 0 {
        sim.player.money += copper as i64;
        sim.events.push(Event {
            name: "PLAYER_MONEY".to_owned(),
            args: Vec::new(),
        });
    }
}

fn c_trade_info_add_trade_money(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut st = borrow_state_mut(state)?;
        let Some(CursorInfo::Money { copper }) = st.cursor_item else {
            return Ok(0);
        };
        let Some(trade) = st.active_trade.as_mut() else {
            return Ok(0);
        };
        trade.player_money += copper;
        trade.deposited_money += copper;
    }
    super::real::cursor_model::clear(state)?;
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_TRADE_MONEY", &[])?;
    Ok(0)
}

/// `SetCursorItemSlot(slot)` — move the cursor-carried item into the
/// 1-based player trade slot. Silent no-op without a trade, without an
/// item cursor, or for out-of-range slots.
fn set_cursor_item_slot(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_i32(state, 1) else {
        return Ok(0);
    };
    move_cursor_item_to_trade_slot(state, slot)
}

fn get_player_trade_money(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_money(state, TradeMoneyOwner::Player)
}

fn get_target_trade_money(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_money(state, TradeMoneyOwner::Target)
}

enum TradeMoneyOwner {
    Player,
    Target,
}

fn get_trade_money(state: &mut LuaState, owner: TradeMoneyOwner) -> LuaResult<u32> {
    let money = borrow_state(state)?
        .active_trade
        .as_ref()
        .map(|trade| match owner {
            TradeMoneyOwner::Player => trade.player_money,
            TradeMoneyOwner::Target => trade.target_money,
        })
        .unwrap_or(0);
    state.push(Val::Num(money as f64));
    Ok(1)
}

enum TradeItemOwner {
    Player,
    Target,
}

fn get_trade_player_item_info(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_item_info(state, TradeItemOwner::Player)
}

fn get_trade_target_item_info(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_item_info(state, TradeItemOwner::Target)
}

fn get_trade_item_info(state: &mut LuaState, owner: TradeItemOwner) -> LuaResult<u32> {
    let item = trade_slot_item(state, &owner);
    let item_id = item.map(|(id, _)| id);
    match item {
        Some((id, count)) => push_trade_item_info(state, id, count, &owner),
        None => push_empty_trade_item_info(state, &owner),
    }
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        // INFERRED R88h119: the TradeFrame consumer compares an empty ID to zero. Era and Anniversary
        // have the same consumer (Blizzard_UIPanels_Game/Classic/TradeFrame.lua:96,140,188).
        if matches!(owner, TradeItemOwner::Player) {
            state.push(Val::Bool(false));
            state.push(Val::Num(item_id.unwrap_or(0) as f64));
            return Ok(8);
        }
        state.push(Val::Num(item_id.unwrap_or(0) as f64));
        return Ok(7);
    }
    Ok(6)
}

fn trade_slot_item(state: &mut LuaState, owner: &TradeItemOwner) -> Option<(u32, i32)> {
    let index = slot_index(stack_i32(state, 1)?)?;
    let sim = borrow_state(state).ok()?;
    let trade = sim.active_trade.as_ref()?;
    let (item_id, quantity) = match owner {
        TradeItemOwner::Player => (
            trade.player_slots[index],
            trade.bag_offers[index]
                .as_ref()
                .map_or(1, |offer| offer.item.stack_count),
        ),
        TradeItemOwner::Target => (trade.target_slots[index], 1),
    };
    (item_id != 0).then_some((item_id, quantity))
}

fn push_empty_trade_item_info(state: &mut LuaState, owner: &TradeItemOwner) {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Num(1.0));
    match owner {
        TradeItemOwner::Player => {
            state.push(Val::Nil);
            state.push(Val::Bool(false));
        }
        TradeItemOwner::Target => {
            state.push(Val::Bool(true));
            state.push(Val::Nil);
        }
    }
}

fn push_trade_item_info(state: &mut LuaState, item_id: u32, count: i32, owner: &TradeItemOwner) {
    let (item, texture) = borrow_state(state).map_or((None, 134400), |sim| {
        (sim.item_info(item_id), sim.shown_item_icon(item_id))
    });
    let name = item.map(|item| item.name).unwrap_or("Unknown Item");
    let quality = item.map(|item| item.quality).unwrap_or(1);

    let name = create_string(state, name);
    state.push(name);
    push_texture(state, texture);
    state.push(Val::Num(f64::from(count)));
    state.push(Val::Num(quality as f64));
    match owner {
        TradeItemOwner::Player => {
            state.push(Val::Nil);
            state.push(Val::Bool(false));
        }
        TradeItemOwner::Target => {
            state.push(Val::Bool(true));
            state.push(Val::Nil);
        }
    }
}

fn get_trade_player_item_link(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_item_link(state, TradeItemOwner::Player)
}

fn get_trade_target_item_link(state: &mut LuaState) -> LuaResult<u32> {
    get_trade_item_link(state, TradeItemOwner::Target)
}

/// Link of a bag item in the player's offer.
fn offered_item_link(state: &mut LuaState, owner: &TradeItemOwner) -> Option<String> {
    let index = slot_index(stack_i32(state, 1)?)?;
    let sim = borrow_state(state).ok()?;
    let offer = match owner {
        TradeItemOwner::Player => sim.active_trade.as_ref()?.bag_offers[index].as_ref()?,
        TradeItemOwner::Target => return None,
    };
    crate::c_api::item_spell::container_item_link(&sim, &offer.item)
}

fn get_trade_item_link(state: &mut LuaState, owner: TradeItemOwner) -> LuaResult<u32> {
    let link = offered_item_link(state, &owner).or_else(|| {
        let (id, _) = trade_slot_item(state, &owner)?;
        let sim = borrow_state(state).ok()?;
        crate::c_api::item_spell::item_link_for_id(&sim, id)
    });
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn click_trade_button(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_i32(state, 1) else {
        return Ok(0);
    };
    if borrow_state(state)?.cursor_item.is_some() {
        return move_cursor_item_to_trade_slot(state, slot);
    }
    let Some(index) = slot_index(slot) else {
        return Ok(0);
    };
    let offer = withdraw_trade_offer(&mut *borrow_state_mut(state)?, index);
    if let Some(offer) = offer {
        let (bag, bag_slot) = offer.source;
        let origin = CursorItemOrigin::Bag {
            bag,
            slot: bag_slot,
        };
        super::real::cursor_model::place_detached_item(state, offer.item, origin)?;
        super::real::cursor_model::legacy_changed(state);
        publish_player_trade_slot(state, slot)?;
    }
    Ok(0)
}

fn withdraw_trade_offer(sim: &mut SimState, index: usize) -> Option<TradeBagOffer> {
    let trade = sim.active_trade.as_mut()?;
    if trade.player_accepted || trade.target_accepted {
        return None;
    }
    let offer = trade.bag_offers[index].take()?;
    trade.player_slots[index] = 0;
    Some(offer)
}

fn move_cursor_item_to_trade_slot(state: &mut LuaState, slot: i32) -> LuaResult<u32> {
    let Some(index) = slot_index(slot) else {
        return Ok(0);
    };
    let staged = stage_cursor_offer(&mut *borrow_state_mut(state)?, index);
    let Some(source) = staged else {
        return Ok(0);
    };
    super::real::cursor_model::clear_and_announce(state)?;
    cursor_hold::publish_source(state, source)?;
    publish_player_trade_slot(state, slot)?;
    Ok(0)
}

fn publish_player_trade_slot(state: &mut LuaState, slot: i32) -> LuaResult<()> {
    super::state_backed_queries::dispatch_event_now(
        state,
        "TRADE_PLAYER_ITEM_CHANGED",
        &[Val::Num(slot as f64)],
    )
}

/// Move the held item into a trade slot. Returns the inventory slot that it left, if any.
/// Simulator model: the trade has the item; the native client only locks its slot.
pub(crate) fn stage_cursor_offer(sim: &mut SimState, index: usize) -> Option<Option<ItemSlot>> {
    let CursorInfo::Item { origin, .. } = *sim.cursor_item.as_ref()? else {
        return None;
    };
    let source = match origin {
        CursorItemOrigin::Bag { bag, slot } => Some((bag, slot)),
        CursorItemOrigin::Unknown => None,
        _ => return None,
    };
    if sim.active_trade.as_ref()?.player_slots[index] != 0 {
        return None;
    }
    let (item, left_slot) = cursor_hold::hand_over_held_item(sim)?;
    let trade = sim.active_trade.as_mut()?;
    trade.player_slots[index] = item.item_id;
    trade.bag_offers[index] = source.map(|source| TradeBagOffer { source, item });
    Some(left_slot)
}

/// A spell that waits for an item takes the item that the trade partner shows in the last slot, which is not traded.
/// The other slots and a click without a waiting spell do nothing (VERIFIED on Retail and Forever, clean room 657).
fn click_target_trade_button(state: &mut LuaState) -> LuaResult<u32> {
    if stack_i32(state, 1) != Some(TRADE_SLOTS as i32) {
        return Ok(0);
    }
    let item = trade_slot_item(state, &TradeItemOwner::Target);
    super::combat_verbs::targeting_cursor::take_item(state, item.map(|(item_id, _)| item_id))?;
    Ok(0)
}

fn slot_index(slot: i32) -> Option<usize> {
    let zero_based = usize::try_from(slot.saturating_sub(1)).ok()?;
    (zero_based < TRADE_SLOTS).then_some(zero_based)
}

fn register_c_trade_info(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_TradeInfo")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "AddTradeMoney",
        c_trade_info_add_trade_money,
    )?;
    table_set_rust_fn_static(state, table_ref, "SetTradeMoney", set_trade_currency)?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "InitiateTrade", initiate_trade)?;
    LuaApiMut::register_function(lua, "AcceptTrade", accept_trade)?;
    LuaApiMut::register_function(
        lua,
        "CancelTradeAccept",
        crate::c_api::c_trade_info::cancel_trade_accept,
    )?;
    LuaApiMut::register_function(lua, "CancelTrade", cancel_trade)?;
    LuaApiMut::register_function(lua, "CloseTrade", close_trade)?;
    LuaApiMut::register_function(lua, "SetTradeCurrency", set_trade_currency)?;
    LuaApiMut::register_function(lua, "SetCursorItemSlot", set_cursor_item_slot)?;
    LuaApiMut::register_function(lua, "GetPlayerTradeMoney", get_player_trade_money)?;
    LuaApiMut::register_function(lua, "GetTargetTradeMoney", get_target_trade_money)?;
    LuaApiMut::register_function(lua, "GetTradePlayerItemInfo", get_trade_player_item_info)?;
    LuaApiMut::register_function(lua, "GetTradeTargetItemInfo", get_trade_target_item_info)?;
    LuaApiMut::register_function(lua, "GetTradePlayerItemLink", get_trade_player_item_link)?;
    LuaApiMut::register_function(lua, "GetTradeTargetItemLink", get_trade_target_item_link)?;
    LuaApiMut::register_function(lua, "ClickTradeButton", click_trade_button)?;
    LuaApiMut::register_function(lua, "ClickTargetTradeButton", click_target_trade_button)?;
    register_c_trade_info(lua.state_mut())?;
    Ok(())
}
